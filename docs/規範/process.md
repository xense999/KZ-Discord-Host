# process — 模組規範（2026-08-21）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `Job::new()` 建立 kill-on-close 的 Job Object。
- `Job::assign(&Child)` 把子程序放進 Job。
- `spawn(&BotSpec) -> io::Result<(Child, Job)>` 啟動 bot。
- `decode_output(&[u8]) -> String` 把一行輸出轉成文字。

`spawn` 使用下列設定：

- 每次啟動建立一個新的 Job。啟動後，`spawn` 立即把子程序放進 Job。
- 子程序使用 `CREATE_NO_WINDOW` 與 `kill_on_drop`。
- stdin 是 null。stdout 與 stderr 使用 pipe。
- 子程序繼承管家的環境變數。`spec.env` 覆寫同名的環境變數。
- 環境變數的值是空白時，`spawn` 不設定該變數。
- 工作目錄是 `effective_cwd()`。

## 單一來源

- 只有本模組呼叫 Job Object、creation flags 與碼頁轉換的 Win32 API。

## 不變量

- 子程序與孫程序都在同一個 Job 中。Job 被 drop 時，Windows 終止整棵程序樹。停止、重開與管家結束都會 drop Job。
- 子程序不顯示主控台視窗。
- 輸出是合法的 UTF-8 時，`decode_output` 使用 UTF-8。其他輸出使用系統 ANSI 碼頁。中文 Windows 的 ANSI 碼頁是 Big5。

## 禁止

- 不在其他地方用 `Command::new` 啟動 bot。改用 `process::spawn`。
- 不送出 Ctrl+C。規格書把 graceful stop 列為 Out of Scope。
