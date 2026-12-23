# tray — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `setup(&AppHandle)` 建立系統匣圖示與選單。
- `show_main(&AppHandle)` 顯示主視窗。
- `show_settings(&AppHandle)` 顯示設定視窗。
- `show_bot(&AppHandle, BotTarget)` 顯示 bot 視窗。
- 型別 `BotTarget { id, draft }`。清單還沒有該 bot 時，`draft` 是新的 BotSpec。
- `quit(&AppHandle)` 結束管家。
- 常數 `MAIN_WINDOW`、`SETTINGS_WINDOW` 與 `BOT_WINDOW`。
- 事件 `prefs-open` 使設定視窗重新讀取內容。事件 `open-bot` 使 bot 視窗顯示指定的 bot。`open-bot` 的內容是 `BotTarget`。

## 單一來源

- 只有本模組定義視窗 label 與系統匣選單的文字。
- 只有 `lib.rs` 的 `RunEvent::Exit` 處理函式在結束時停止 bot。Job Object 是備用的保護。

## 不變量

- `tauri.conf.json` 宣告主視窗、設定視窗與 bot 視窗。執行時不建立新視窗。
- 管家只隱藏視窗。管家不銷毀視窗。`lib.rs` 攔截 `CloseRequested` 事件。主視窗直接隱藏。其他視窗收到 `ask-close` 事件。有未儲存的修改時，該視窗先詢問使用者。
- 左鍵按一下或按兩下系統匣圖示時，管家顯示主視窗。
- 右鍵選單有「顯示」與「結束」。「結束」不要求確認。

## 禁止

- 不在其他地方呼叫 `app.exit`。改用 `tray::quit`。
