# supervisor — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。

## 公開介面

- `Supervisor` 提供下列方法：
  - `Supervisor::new(sink, logs_dir, &[BotSpec])`
  - `upsert(spec)`
  - `remove(id)`
  - `specs()`
  - `statuses()`
  - `log_tail(id)`
  - `start(id)`
  - `stop(id)`
  - `restart(id)`
  - `shutdown_all()`
- `EventSink` trait 有 `on_state`、`on_log` 與 `on_failing` 3 個方法。Tauri 端用 emit 實作 `EventSink`。測試用 channel 實作 `EventSink`。
- 型別 `BotState { Stopped | Starting | Running{pid,since_ms} | Backoff{until_ms,attempt} | Stopping }`。
- 型別 `StateEvent { id, state, restarts, last_error, needs_restart, problems }`。
- 型別 `LogEvent`。
- 函式 `backoff_delay(attempt)`。
- 常數 `BACKOFF_BASE`、`BACKOFF_MAX`、`STABLE_AFTER` 與 `NOTIFY_AFTER`。

## 單一來源

- 只有 Supervisor 持有權威狀態。前端不自行推算狀態。
- 只有 `backoff_delay` 定義退避公式。第 1 次等待 3 s。每次等待時間是前一次的 2 倍。上限是 300 s。
- 清單順序等於插入順序（Vec）。UI 與 `config.json` 使用這個順序。

## 不變量

### 啟動與停止

- 1 個 bot 同時最多有 1 個 `Run`。
- bot 已經有 `Run` 時，`start` 回傳 Err。
- `BotSpec::problem_text()` 有內容時，`start` 回傳 Err。Err 寫出需要修正的環境變數。
- `stop` 進行中，`Run` 仍然占住 Slot。這時 `start` 回傳 Err。task 結束後，Supervisor 才釋放 Slot。
- `stop` 等待 task 結束。等待時間超過 10 s 時，Supervisor 對 task 執行 abort。abort 使 Job 被 drop。Windows 因此終止整棵程序樹。
- 使用者執行 `stop` 後，Supervisor 不自動重開 bot。
- `stop` 回傳時，子程序與孫程序都已經結束。另一個 `stop` 正在進行時是例外。這時第二個 `stop` 立即回傳。
- `remove` 先從清單移除 Slot。然後 `remove` 停止 bot。因此 `start` 在移除途中找不到該 bot。
- `shutdown_all` 完成後，所有 bot 的狀態是 Stopped。

### 自動重開

- bot 非預期退出時，Supervisor 使 bot 進入 Backoff。
- bot 在 Running 狀態滿 60 s 時，Supervisor 把 attempt 歸零。
- bot 連續失敗 5 次時，Supervisor 呼叫 1 次 `on_failing`。然後 Supervisor 繼續重試。attempt 歸零後，Supervisor 重新計算次數。
- 啟動失敗也算 1 次失敗。

### 修改設定

- 每次啟動都讀取最新的 BotSpec。
- bot 在 Backoff 時，`upsert` 比較新舊定義。`launches_same` 是 false 時，Supervisor 立即用新定義啟動 bot。`problem_text()` 改變時，Supervisor 也立即啟動 bot。attempt 歸零。
- bot 在 Running 時，`upsert` 不中斷 bot。`launches_same` 是 false 時，`needs_restart` 是 true。bot 重開後，`needs_restart` 是 false。

### 失敗原因

- `last_error` 保存最近一次失敗的原因。
- `start` 成功或使用者執行 `stop` 時，Supervisor 清除 `last_error`。

### Log 讀取

- 子程序停止或崩潰後，Supervisor 先 drop Job。然後 Supervisor 等待 log 讀取完成。drop Job 會關閉孫程序持有的 pipe。因此 log 讀取不會卡住。
- Supervisor 以原始位元組逐行讀取 log。`process::decode_output` 把每一行轉成文字。
- 任何一行解碼失敗時，Supervisor 繼續讀取。讀取停止會使 pipe 填滿。pipe 填滿會使 bot 卡在寫入。

### 錯誤

- 方法以 `String` 回傳錯誤。IPC 直接使用這個字串。這是刻意的簡化。不需要補上 enum。

## 禁止

- 不在 supervisor 內直接 emit Tauri 事件。改用 `EventSink`。`EventSink` 使測試可以取代 Tauri。
- 持有 `slots` 鎖時，不執行 await。
