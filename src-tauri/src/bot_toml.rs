//! `bot.toml`: what a bot says about itself. Fills in a new bot and keeps the
//! settings of an existing one in step with the file. Secret values are never read from it.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::config::{BotSpec, EnvKind, EnvVar};

pub const MANIFEST_FILE_NAME: &str = "bot.toml";

/// How far above the exe the manifest may sit (`target\\<triple>\\release\\bot.exe`).
const MAX_LEVELS: usize = 4;

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("讀取 {MANIFEST_FILE_NAME} 失敗：{0}")]
    Io(#[from] std::io::Error),
    #[error("{MANIFEST_FILE_NAME} 格式錯誤：{0}")]
    Parse(#[from] toml::de::Error),
    #[error("這個資料夾沒有 {MANIFEST_FILE_NAME}，請改按「新增」選 bot 的 exe")]
    Missing,
    #[error("{MANIFEST_FILE_NAME} 寫的執行檔不存在：{0}")]
    NoExe(String),
}

#[derive(Deserialize)]
struct Manifest {
    name: String,
    exe: PathBuf,
    #[serde(default)]
    args: Vec<String>,
    cwd: Option<PathBuf>,
    #[serde(default = "default_true")]
    autostart: bool,
    #[serde(default)]
    env: Vec<ManifestEnv>,
}

#[derive(Deserialize)]
struct ManifestEnv {
    name: String,
    label: Option<String>,
    #[serde(rename = "type", default)]
    kind: EnvKind,
    /// Older spelling of `type = "secret"`.
    #[serde(default)]
    secret: bool,
    required: Option<bool>,
    #[serde(alias = "value")]
    default: Option<toml::Value>,
    description: Option<String>,
    group: Option<String>,
    min: Option<i64>,
    max: Option<i64>,
    unit: Option<String>,
    #[serde(default)]
    options: Vec<String>,
}

fn default_true() -> bool {
    true
}

impl ManifestEnv {
    /// The setting as a new bot gets it: the default value filled in.
    fn into_var(self) -> EnvVar {
        let secret = self.secret || self.kind == EnvKind::Secret;
        let kind = if secret { EnvKind::Secret } else { self.kind };
        let default = match self.default {
            _ if secret => None,
            Some(toml::Value::String(s)) => Some(s),
            Some(other) => Some(other.to_string()),
            None if kind == EnvKind::Toggle => Some("false".into()),
            None => None,
        }
        .filter(|s| !s.is_empty());
        EnvVar {
            name: self.name.trim().to_string(),
            value: default.clone().unwrap_or_default(),
            secret,
            description: self.description,
            label: self.label,
            kind,
            required: self.required.unwrap_or(default.is_none()),
            default,
            group: self.group,
            min: self.min,
            max: self.max,
            unit: self.unit,
            options: self.options,
            declared: true,
            is_new: false,
        }
    }
}

fn resolve(base: &Path, p: &Path) -> PathBuf {
    tidy(&base.join(p))
}

/// One spelling per file (`\\` only, no `.` or `..`), so that the same exe is
/// recognised. A bare name such as `cmd.exe` stays: it is looked up in PATH.
fn tidy(p: &Path) -> PathBuf {
    if !p.is_absolute() {
        return p.to_path_buf();
    }
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// The manifest that describes `exe`, with its folder. One that names another
/// exe is not about this bot. A broken file is reported only when it sits
/// right next to the exe or in `known`, the folder the bot was imported from;
/// further up it may belong to something else.
fn find(exe: &Path, known: Option<&Path>) -> Result<Option<(PathBuf, Manifest)>, ManifestError> {
    let near = exe.ancestors().skip(1).take(MAX_LEVELS).enumerate().map(|(level, dir)| (level == 0, dir));
    for (ours, dir) in known.map(|dir| (true, dir)).into_iter().chain(near) {
        match read(dir) {
            Ok(m) if same_file(&resolve(dir, &m.exe), exe) => return Ok(Some((dir.to_path_buf(), m))),
            Err(ManifestError::Missing) => {}
            Err(e) if ours => return Err(e),
            _ => {}
        }
    }
    Ok(None)
}

fn read(folder: &Path) -> Result<Manifest, ManifestError> {
    let path = folder.join(MANIFEST_FILE_NAME);
    if !path.is_file() {
        return Err(ManifestError::Missing);
    }
    Ok(toml::from_str(&std::fs::read_to_string(&path)?)?)
}

/// A new bot from the manifest in `folder`, wherever its exe is.
pub fn import(folder: &Path) -> Result<BotSpec, ManifestError> {
    let manifest = read(folder)?;
    let exe = resolve(folder, &manifest.exe);
    if !exe.is_file() {
        return Err(ManifestError::NoExe(manifest.exe.display().to_string()));
    }
    Ok(described(exe, folder.to_path_buf(), manifest))
}

/// A new bot for `exe`. Without a manifest only the name can be guessed.
pub fn draft(exe: &Path) -> Result<BotSpec, ManifestError> {
    let exe = tidy(exe);
    Ok(match find(&exe, None)? {
        Some((dir, m)) => described(exe, dir, m),
        None => BotSpec { id: BotSpec::new_id(), name: stem(&exe), exe, ..Default::default() },
    })
}

fn stem(exe: &Path) -> String {
    exe.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

fn described(exe: PathBuf, dir: PathBuf, m: Manifest) -> BotSpec {
    let name = m.name.trim();
    BotSpec {
        id: BotSpec::new_id(),
        name: if name.is_empty() { stem(&exe) } else { name.to_string() },
        exe,
        args: m.args,
        cwd: Some(m.cwd.map(|c| resolve(&dir, &c)).unwrap_or_else(|| dir.clone())),
        manifest_dir: Some(dir),
        env: m.env.into_iter().map(ManifestEnv::into_var).collect(),
        autostart: m.autostart,
    }
}

/// Bring `spec.env` in step with the manifest next to its exe: descriptions
/// and order come from the file, values stay the user's. A variable the file
/// no longer lists is kept as one added by hand, so no value is ever lost; a
/// blank one goes, and none of them keeps the bot from starting any more.
pub fn sync(spec: &mut BotSpec) -> Result<(), ManifestError> {
    spec.exe = tidy(&spec.exe);
    let Some((_, m)) = find(&spec.exe, spec.manifest_dir.as_deref())? else { return Ok(()) };
    let mut old = std::mem::take(&mut spec.env);
    for mut var in m.env.into_iter().map(ManifestEnv::into_var) {
        match old.iter().position(|o| o.name == var.name) {
            Some(i) => {
                let was = old.remove(i);
                if was.declared || !was.value.is_empty() {
                    var.value = was.value;
                }
                var.is_new = was.is_new;
            }
            None => var.is_new = true,
        }
        spec.env.push(var);
    }
    for v in old {
        if !v.declared {
            spec.env.push(v);
        } else if !v.value.is_empty() {
            spec.env.push(EnvVar { name: v.name, value: v.value, secret: v.secret, required: false, ..Default::default() });
        }
    }
    Ok(())
}

/// Point an existing bot at another exe, keeping the values it has.
pub fn change_exe(spec: &mut BotSpec, exe: &Path) -> Result<(), ManifestError> {
    let fresh = draft(exe)?;
    spec.exe = fresh.exe;
    spec.cwd = fresh.cwd;
    spec.manifest_dir = fresh.manifest_dir;
    sync(spec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn folder_with(toml_text: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(MANIFEST_FILE_NAME), toml_text).unwrap();
        let exe = dir.path().join("bot.exe");
        fs::write(&exe, b"").unwrap();
        (dir, exe)
    }

    const FULL: &str = r#"
name = "Voice"
description = "demo"
exe = "bot.exe"
args = ["--a", "b"]
cwd = "work"
autostart = false

[[env]]
name = "DISCORD_TOKEN"
secret = true
value = "should-be-ignored"

[[env]]
name = "CHANNEL"
label = "觸發頻道"
type = "id"
group = "頻道"

[[env]]
name = "LIMIT"
type = "number"
default = 5
max = 99
unit = "人"

[[env]]
name = "LOCKED"
type = "toggle"

[[env]]
name = "MODE"
value = "prod"
"#;

    #[test]
    fn full_manifest_fills_a_new_bot() {
        let (dir, exe) = folder_with(FULL);
        let spec = draft(&exe).unwrap();
        assert_eq!(spec.name, "Voice");
        assert_eq!(spec.args, vec!["--a", "b"]);
        assert_eq!(spec.cwd, Some(dir.path().join("work")));
        assert!(!spec.autostart && !spec.id.is_empty());
        let [token, channel, limit, locked, mode] = &spec.env[..] else { panic!("{:?}", spec.env) };
        assert!(token.secret && token.required && token.kind == EnvKind::Secret);
        assert_eq!(token.value, "", "secret values are never taken from the manifest");
        assert_eq!((channel.title(), channel.kind, channel.required), ("觸發頻道", EnvKind::Id, true));
        assert_eq!((limit.value.as_str(), limit.required, limit.max), ("5", false, Some(99)));
        assert_eq!(locked.value, "false");
        assert_eq!(mode.value, "prod", "`value` is the older name of `default`");
        assert_eq!(spec.problem_text().as_deref(), Some("還沒填 DISCORD_TOKEN、觸發頻道"));
    }

    #[test]
    fn exe_without_a_manifest_of_its_own_gets_a_bare_draft() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("my-bot.exe");
        fs::write(&exe, b"").unwrap();
        let spec = draft(&exe).unwrap();
        assert_eq!((spec.name.as_str(), spec.env.len(), spec.cwd), ("my-bot", 0, None));

        let (dir, _) = folder_with(FULL);
        let other = dir.path().join("other.exe");
        fs::write(&other, b"").unwrap();
        assert_eq!(draft(&other).unwrap().name, "other", "the manifest is about another exe");
    }

    #[test]
    fn manifest_above_the_exe_is_found() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("target/release")).unwrap();
        let exe = dir.path().join("target/release/x.exe");
        fs::write(&exe, b"").unwrap();
        fs::write(dir.path().join(MANIFEST_FILE_NAME), "name = \"x bot\"\nexe = \"target/release/x.exe\"\n").unwrap();
        let spec = draft(&exe).unwrap();
        assert_eq!((spec.name.as_str(), spec.cwd.as_deref()), ("x bot", Some(dir.path())));
    }

    #[test]
    fn a_folder_gives_a_bot() {
        let (dir, exe) = folder_with(FULL);
        let spec = import(dir.path()).unwrap();
        assert_eq!((spec.name.as_str(), spec.exe.as_path(), spec.env.len()), ("Voice", exe.as_path(), 5));
        fs::remove_file(&exe).unwrap();
        assert!(matches!(import(dir.path()), Err(ManifestError::NoExe(_))));
        fs::remove_file(dir.path().join(MANIFEST_FILE_NAME)).unwrap();
        assert!(matches!(import(dir.path()), Err(ManifestError::Missing)));
    }

    #[test]
    fn a_manifest_far_from_its_exe_keeps_describing_it() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("about");
        fs::create_dir_all(&folder).unwrap();
        fs::create_dir_all(root.path().join("dist")).unwrap();
        fs::write(root.path().join("dist/bot.exe"), b"").unwrap();
        let text = "name = \"far\"\nexe = \"../dist/./bot.exe\"\n[[env]]\nname = \"A\"\n";
        fs::write(folder.join(MANIFEST_FILE_NAME), text).unwrap();
        let mut spec = import(&folder).unwrap();
        assert_eq!((spec.name.as_str(), spec.env.len()), ("far", 1));
        assert_eq!(spec.exe.to_str(), root.path().join("dist").join("bot.exe").to_str(), "spelled like a picked file");
        fs::write(folder.join(MANIFEST_FILE_NAME), format!("{text}[[env]]\nname = \"B\"\n")).unwrap();
        sync(&mut spec).unwrap();
        assert_eq!(spec.env.len(), 2, "an updated file is still found");
    }

    #[test]
    fn a_setting_the_bot_dropped_no_longer_blocks_it() {
        let (_dir, exe) = folder_with("name = \"x\"\nexe = \"bot.exe\"\n");
        let var = |n: &str, v: &str, declared| EnvVar { name: n.into(), value: v.into(), kind: EnvKind::Id, declared, ..Default::default() };
        let mut spec = BotSpec { exe, env: vec![var("BLANK", "", true), var("OLD", "abc", true), var("MINE", "", false)], ..Default::default() };
        sync(&mut spec).unwrap();
        let names: Vec<_> = spec.env.iter().map(|v| v.name.as_str()).collect();
        assert_eq!(names, ["OLD", "MINE"]);
        assert!(spec.env[0].problem().is_none() && !spec.env[0].declared);
    }

    #[test]
    fn broken_manifest_is_reported() {
        let (_dir, exe) = folder_with("name = \"x\"\n");
        assert!(matches!(draft(&exe), Err(ManifestError::Parse(_))), "exe is required");
        let (_dir, exe) = folder_with("name = \"x\"\nexe = \"bot.exe\"\n[[env]]\nname = \"A\"\ntype = \"nubmer\"\n");
        assert!(matches!(draft(&exe), Err(ManifestError::Parse(_))), "a misspelt type must not pass silently");
    }

    #[test]
    fn sync_keeps_values_marks_new_ones_and_loses_nothing() {
        let (_dir, exe) = folder_with(FULL);
        let var = |n: &str, v: &str| EnvVar { name: n.into(), value: v.into(), secret: true, ..Default::default() };
        let mut spec = BotSpec {
            exe,
            env: vec![var("CHANNEL", "1071376637800763412"), var("GONE", "keep"), var("DISCORD_TOKEN", "t0k")],
            ..Default::default()
        };
        sync(&mut spec).unwrap();
        let names: Vec<_> = spec.env.iter().map(|v| v.name.as_str()).collect();
        assert_eq!(names, ["DISCORD_TOKEN", "CHANNEL", "LIMIT", "LOCKED", "MODE", "GONE"]);
        assert_eq!(spec.env[0].value, "t0k");
        assert!(!spec.env[1].secret && spec.env[1].value == "1071376637800763412");
        assert_eq!(spec.env.iter().filter(|v| v.is_new).count(), 3);
        assert_eq!((spec.env[2].value.as_str(), spec.env[5].value.as_str()), ("5", "keep"));

        // A default the user cleared stays cleared; a second pass changes nothing.
        spec.env[2].value.clear();
        let before = spec.clone();
        sync(&mut spec).unwrap();
        assert_eq!(spec, before);
    }

    #[test]
    fn change_exe_keeps_the_values() {
        let (dir, exe) = folder_with(FULL);
        let mut spec = draft(&exe).unwrap();
        spec.env[0].value = "t0k".into();
        let (dir2, exe2) = folder_with(FULL);
        change_exe(&mut spec, &exe2).unwrap();
        assert_eq!((spec.exe.as_path(), spec.env[0].value.as_str()), (exe2.as_path(), "t0k"));
        assert_eq!(spec.cwd, Some(dir2.path().join("work")));
        drop(dir);
    }
}
