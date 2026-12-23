# config — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- 型別 `Config { schema_version, bots }`。
- 型別 `BotSpec { id, name, exe, args, cwd?, env, autostart }`。
- 型別 `EnvVar { name, value, secret, description? }`。
- `load(path) -> Result<Config, ConfigError>` 讀取設定檔。
- `load_or_back_up(path) -> (Config, Option<String>)` 供啟動時使用。
- `save(path, &Config)` 寫入設定檔。
- `app_dir()`、`config_path()` 與 `logs_dir()` 回傳 `%APPDATA%\KZ Discord Host\` 下的路徑。
- `ensure_logs_dir() -> io::Result<PathBuf>` 建立並回傳 log 資料夾。
- `migrate_legacy_dir()` 把舊資料夾 `%APPDATA%\KZ Bot Host\` 搬到新位置。
- `BotSpec` 提供下列方法：
  - `new_id()`
  - `normalize() -> Result<(), String>`
  - `effective_cwd()`
  - `missing_env()` 回傳沒有值的環境變數名稱。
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

- `normalize` 移除名稱前後的空白。名稱是空白時，`normalize` 回傳錯誤。exe 是空白時，`normalize` 回傳錯誤。id 是空白時，`normalize` 補上 id。
- `launches_same` 比較 exe、args、cwd，以及環境變數的名稱與值。`launches_same` 不比較 bot 名稱與 `autostart`。

## 禁止

- 不在其他模組自行組合 AppData 路徑。改為呼叫本模組的路徑函式。
