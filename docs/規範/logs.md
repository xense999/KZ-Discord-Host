# logs — 模組規範（2026-08-21）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `BotLogger::new(logs_dir, bot_id)`。
- `append(Stream, line) -> LogLine` 記錄一行。
- `tail() -> Vec<LogLine>` 回傳環形緩衝的內容。
- 型別 `LogLine { seq, ts, stream, line }`。
- 型別 `Stream { Stdout, Stderr, System }`。
- 常數 `RING_CAPACITY` 是 500 行。
- 常數 `MAX_FILE_BYTES` 是 5 MB。
- 常數 `KEEP_ROTATED` 是 3 個檔案。

## 單一來源

- 只有本模組定義檔名規則。目前的檔案是 `<id>.log`。輪替後的檔案是 `<id>.1.log` 到 `<id>.3.log`。
- 只有本模組定義行格式。行格式是 `ts [OUT|ERR|SYS] line`。

## 不變量

- 每個 bot 的 `seq` 從 0 開始遞增。前端用 `seq` 判斷一行 log 是不是已經存在。
- 環形緩衝的行數不超過 `RING_CAPACITY`。
- 寫檔失敗時，`append` 忽略錯誤。因此硬碟空間不足時，Supervisor 繼續執行。

## 禁止

- 前端不直接讀取紀錄檔來顯示即時 log。改用 `bot-log` 事件與 `get_log_tail`。
