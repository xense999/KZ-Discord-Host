# autostart — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

- `is_enabled(&AppHandle)` 回傳開機自啟的狀態。
- `set_enabled(&AppHandle, bool)` 改變開機自啟的狀態。
- `migrate_legacy(&AppHandle)` 把舊登錄項換成新登錄項。
- `launched_minimized()` 判斷本次啟動有沒有帶 `--minimized`。
- 常數 `MINIMIZED_FLAG` 的值是 `--minimized`。
- 常數 `RUN_KEY_NAME` 的值是 `KZ Discord Host`。

## 單一來源

- 只有本模組定義 `--minimized` 旗標字串。plugin 註冊與啟動判斷使用同一個常數。
- 登錄檔是開機自啟狀態的真實來源。`config.json` 不保存這個狀態。

## 不變量

- 開機自啟一律帶 `--minimized`。
- `RUN_KEY_NAME` 固定使用 ASCII 字元。顯示名稱改變時，登錄項仍然有效。
- 舊登錄項 `KZ Bot Host` 啟用時，`migrate_legacy` 先刪除舊登錄項。然後 `migrate_legacy` 啟用新登錄項。
- 只有 release 版執行 `migrate_legacy`。dev 版不改變安裝版的登錄項。

## 禁止

- 不自行呼叫登錄檔 API。改用 `tauri-plugin-autostart` 與 `auto_launch`。
