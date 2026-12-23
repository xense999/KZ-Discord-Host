# tray — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `setup(&AppHandle)` 建立系統匣圖示與選單。
- `show_main(&AppHandle)` 顯示主視窗。
- `show_settings(&AppHandle)` 顯示設定視窗。
- `quit(&AppHandle)` 結束管家。
- 常數 `MAIN_WINDOW` 與 `SETTINGS_WINDOW`。

## 單一來源

- 只有本模組定義視窗 label 與系統匣選單的文字。
- 只有 `lib.rs` 的 `RunEvent::Exit` 處理函式在結束時停止 bot。Job Object 是備用的保護。

## 不變量

- `tauri.conf.json` 宣告主視窗與設定視窗。
- 管家只隱藏視窗。管家不銷毀視窗。標題列的關閉按鈕呼叫 `hide`。`lib.rs` 攔截 `CloseRequested` 事件。然後 `lib.rs` 隱藏視窗。
- 左鍵按一下或按兩下系統匣圖示時，管家顯示主視窗。
- 右鍵選單有「顯示」與「結束」。「結束」不要求確認。

## 禁止

- 不在其他地方呼叫 `app.exit`。改用 `tray::quit`。
