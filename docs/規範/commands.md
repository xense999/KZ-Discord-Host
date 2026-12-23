# commands（Tauri IPC） — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

前端可以 invoke 下列命令：

- bot 清單：`list_bots`、`list_status`、`upsert_bot`、`remove_bot`
- bot 設定：`import_folder`、`draft_bot`、`change_exe`、`sync_bot`、`check_env`
- bot 操作：`start_bot`、`stop_bot`、`restart_bot`
- 紀錄：`get_log_tail`、`open_log_file`、`open_logs_dir`
- 管家：`startup_notice`、`get_host_autostart`、`set_host_autostart`、`get_notify_failing`、`set_notify_failing`、`config_path`
- 視窗：`open_settings`、`open_bot_window`

後端發出下列事件。`lib.rs` 定義事件名稱的常數。

- `bot-state` 的內容是 `StateEvent`。
- `bot-log` 的內容是 `LogEvent`。
- `bots-changed` 沒有內容。bot 清單改變後，後端發出 `bots-changed`。

`tray.rs` 定義開啟視窗的事件。`docs/規範/tray.md` 列出這些事件。

## 單一來源

- `AppState` 定義在 `app_state.rs`。
- 只有 `AppState` 的 `upsert`、`remove`、`sync` 與 `set_notify_failing` 可以改變設定並存檔。

## 不變量

- 每個命令只轉呼叫對應的模組。命令把錯誤轉成字串。命令不含業務邏輯。
- `AppState::upsert` 與 `AppState::remove` 先寫入 `config.json`。寫入成功後，AppState 才改變 Supervisor。寫入失敗時，清單保持原樣。
- `edit_lock` 使清單的改動依序執行。2 個存檔不會同時寫入同一個 `.tmp` 檔。
- `BotSpec::normalize()` 驗證欄位。`BotSpec::normalize()` 也補上 id。命令不自行驗證。
- `sync_bot` 使用 exe 旁邊的 `bot.toml` 更新一個 bot。管家啟動時，也為每個 bot 執行相同的動作。
- `open_bot_window` 的參數是 `BotTarget`。`docs/規範/tray.md` 說明 `BotTarget`。
- 紀錄檔不存在時，`open_log_file` 回傳錯誤。

## 禁止

- 不在命令裡直接操作檔案或程序。改為呼叫對應的模組。
