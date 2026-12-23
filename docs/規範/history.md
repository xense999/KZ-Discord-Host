# history — 模組規範（2026-12-23）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `History::load(path)` 讀取 `history.json`。
- `record(id, &BotState, now)` 記錄狀態的改變。
- `tick(now)` 延長進行中的時段，然後存檔。呼叫端每 60 s 呼叫 1 次。
- `spans(id, now) -> Vec<Span>` 回傳一個 bot 的時段。
- `forget(id)` 刪除一個 bot 的時段。
- 型別 `Span { from, to, up }`。
- 常數 `WINDOW_MS` 是 24 時。常數 `SAVE_EVERY` 是 60 s。

## 單一來源

- 只有本模組讀寫 `history.json`。`config::history_path()` 定義該檔的路徑。

## 不變量

- bot 在 Running 時，`up` 是 true。bot 在 Backoff 時，`up` 是 false。其他狀態不產生時段。
- 本模組刪除 24 時以前的時段。
- `history.json` 遺失或損壞時，本模組從空白開始。這個檔案不影響 bot 的執行。

## 禁止

- 不用本模組判斷 bot 目前的狀態。改用 `Supervisor::statuses`。
