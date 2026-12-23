# config — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- 型別 `Config { schema_version, bots, notify_failing }`。
- 型別 `BotSpec { id, name, exe, args, cwd?, env, autostart }`。
- 型別 `EnvVar`。`EnvVar` 包含名稱、值，以及 `bot.toml` 對該變數的說明。
- 型別 `EnvKind { Text | Secret | Id | Number | Toggle | Choice }`。
- `EnvVar::problem()` 回傳該值不能使用的原因。
- `load(path) -> Result<Config, ConfigError>` 讀取設定檔。
- `load_or_back_up(path) -> (Config, Option<String>)` 供啟動時使用。
- `save(path, &Config)` 寫入設定檔。
- `app_dir()`、`config_path()`、`history_path()` 與 `logs_dir()` 回傳 `%APPDATA%\KZ Discord Host\` 下的路徑。
- `ensure_logs_dir() -> io::Result<PathBuf>` 建立並回傳 log 資料夾。
- `migrate_legacy_dir()` 把舊資料夾 `%APPDATA%\KZ Bot Host\` 搬到新位置。
- `BotSpec` 提供下列方法：
  - `new_id()`
  - `normalize() -> Result<(), String>`
  - `effective_cwd()`
  - `problems()` 回傳需要修正的環境變數數量。
  - `problem_text()` 用一個句子寫出需要修正的環境變數。
  - `launches_same(&other)` 判斷 2 個定義會不會啟動相同的程序。

## 單一來源

- 只有本模組定義設定檔路徑與 schema 版本。
- 設定檔以明文保存秘密值。理由見 `docs/架構藍圖.md` 的決策（2026-08-21）。本模組不加密。

## 不變量

### 讀取

- 設定檔不存在時，`load` 回傳預設值。
- 設定檔損壞時，`load` 回傳 Err。`load` 不改變原檔。
- 讀取失敗時，`load_or_back_up` 先把原檔複製成 `config.json.broken-<時間>`。然後 `load_or_back_up` 回傳空白設定與提示字串。備份失敗時，提示字串說明備份失敗。

### 寫入

- `save` 先寫入 `.json.tmp`。然後 `save` 用 rename 取代原檔。
- `save` 之後，`load` 回傳等值的設定。測試驗證這一點。

### 搬移舊資料

- 新資料夾存在時，`migrate_legacy_dir` 不執行任何動作。
- 舊資料夾無法搬移時，`migrate_legacy_dir` 只複製 `config.json`。

### BotSpec

- `normalize` 移除名稱前後的空白。名稱是空白時，`normalize` 回傳錯誤。exe 是空白時，`normalize` 回傳錯誤。id 是空白時，`normalize` 補上 id。`normalize` 刪除沒有名稱的環境變數。`normalize` 把 `is_new` 設為 false。
- `launches_same` 比較 exe、args、cwd，以及環境變數的名稱與值。`launches_same` 忽略空白的環境變數與順序。`launches_same` 不比較 bot 名稱與 `autostart`。

### 環境變數的檢查

- `Id` 是 17 到 20 位數字。
- `Number` 是 `min` 到 `max` 的整數。
- `Toggle` 是 `true` 或 `false`。
- `Choice` 是 `options` 的其中一個。
- 空白的必填變數有問題。空白的選填變數沒有問題。

## 禁止

- 不在前端重寫檢查規則。改用 `check_env` 命令。

- 不在其他模組自行組合 AppData 路徑。改為呼叫本模組的路徑函式。
