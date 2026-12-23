# bot_toml — 模組規範（2026-08-21）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `import(dir) -> Result<BotSpec, ImportError>` 讀取 `<dir>/bot.toml`。
- 常數 `MANIFEST_FILE_NAME`。

## 單一來源

- 只有本模組的 `Manifest` 型別定義 `bot.toml` 的欄位：
  - 頂層欄位是 `name`、`exe`、`args`、`cwd` 與 `autostart`。
  - `[[env]]` 的欄位是 `name`、`secret`、`description` 與 `value`。
- 頂層的 `description` 沒有消費者。serde 預設略過未知欄位。因此作者可以在 `bot.toml` 寫 `description`。

## 不變量

- 本模組以 `bot.toml` 所在的資料夾解析相對路徑。
- `cwd` 的預設值是 `bot.toml` 所在的資料夾。
- `secret = true` 時，本模組忽略 `value`。匯入後的值是空白。使用者在 UI 補填這個值。
- exe 不存在時，本模組回傳錯誤。本模組不產生不完整的 BotSpec。
- 每次匯入都產生新的 `id`。前端負責找出已經加入的 bot。

## 禁止

- 不在本模組讀寫 `config.json`。改為回傳 BotSpec 草稿。commands 與 AppState 負責存檔。
