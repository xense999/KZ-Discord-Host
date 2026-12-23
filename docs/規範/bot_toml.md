# bot_toml — 模組規範（2026-12-23）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `import(folder) -> Result<BotSpec, ManifestError>` 用資料夾的 `bot.toml` 建立新的 BotSpec。
- `draft(exe) -> Result<BotSpec, ManifestError>` 為一個 exe 建立新的 BotSpec。
- `sync(&mut spec) -> Result<(), ManifestError>` 使環境變數的說明與 `bot.toml` 一致。
- `change_exe(&mut spec, exe) -> Result<(), ManifestError>` 更換 exe。`change_exe` 保留已經填好的值。
- 常數 `MANIFEST_FILE_NAME`。

## 單一來源

- 只有本模組的 `Manifest` 型別定義 `bot.toml` 的欄位。`README.md` 的 `bot.toml` 格式一節說明每個欄位。
- bot 用 `group` 宣告設定的分類。Host 不推測分類。

## 不變量

### 尋找 bot.toml

- BotSpec 的 `manifest_dir` 有值時，本模組先檢查該資料夾。因此 exe 可以在其他資料夾。
- 然後本模組從 exe 的資料夾往上尋找 `bot.toml`。本模組最多檢查 4 個資料夾。
- `bot.toml` 的 `exe` 指向其他檔案時，本模組忽略該 `bot.toml`。
- 資料夾沒有 `bot.toml` 時，`import` 回傳錯誤。`bot.toml` 指定的 exe 不存在時，`import` 也回傳錯誤。
- 本模組統一 exe 路徑的寫法。路徑只使用 `\`，並且不包含 `.` 與 `..`。因此前端可以比較 2 個路徑。
- 本模組不讀取 exe 的內容。沒有 `bot.toml` 時，使用者手動新增環境變數。
- exe 旁邊的 `bot.toml` 格式錯誤時，本模組回傳錯誤。`type` 的拼字錯誤也是格式錯誤。
- 本模組以 `bot.toml` 所在的資料夾解析相對路徑。該資料夾也是 `cwd` 的預設值。

### 環境變數

- `type` 是 `secret` 時，本模組忽略預設值。舊寫法 `secret = true` 的效果相同。
- `default` 的舊名稱是 `value`。2 個名稱都有效。
- 沒有寫 `required` 時，沒有預設值的環境變數是必填。
- `sync` 不改變使用者的值。`sync` 為新出現的環境變數標記 `is_new`。
- `bot.toml` 刪除一個環境變數後，`sync` 保留有值的變數。`declared` 與 `required` 變成 false。`type` 變成 `text`。`sync` 刪除沒有值的變數。因此舊的變數不會阻止 bot 啟動。
- `sync` 不改變使用者手動新增的變數。

## 禁止

- 不在本模組讀寫 `config.json`。改為回傳 BotSpec。commands 與 AppState 負責存檔。
