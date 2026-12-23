# 前端（store 與 UI） — 模組規範（2026-08-21，2026-12-23 更新）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

### store

Pinia store `useBotsStore` 提供下列內容：

- 資料：`bots`、`statuses`、`logs`、`selectedId`、`selected`、`expanded`
- 訊息：`startupNotice`、`error`、`notice`
- 設定：`hostAutostart`、`configPath`
- 頁面：`page`、`editDirty`
- 讀取：`init`、`loadSettings`、`select`
- 操作 bot：`start`、`stop`、`restart`、`upsert`、`remove`、`importFolder`、`setAutostart`
- 操作管家：`setHostAutostart`、`openLogsDir`、`openLogFile`、`openSettings`
- 切換頁面：`edit`、`home`、`mayLeaveEdit`

### 視窗與元件

- `main.ts` 依視窗的 label 選擇 `App.vue` 或 `SettingsWindow.vue`。
- `App.vue` 是主視窗。`HomePage.vue` 顯示清單。右側顯示 `BotDetail.vue` 或 `EditPage.vue`。
- `SettingsWindow.vue` 是設定視窗。`SettingsPage.vue` 顯示設定內容。
- `AppTitlebar`、`AppTooltip` 與 `ToastPop` 是 2 個視窗共用的元件。
- `scale.ts` 抵銷 Windows 的文字縮放。
- `status.ts` 的 `statusText` 產生狀態文字。
- `types.ts` 集中所有型別。這些型別與 Rust 的型別對應。

## 單一來源

- 只有 store 呼叫 IPC 與訂閱事件。元件不直接使用 `invoke`。
- 選檔對話框與視窗 API 是例外。元件可以直接使用這 2 種 API。
- `RING_CAPACITY`（Rust）決定 log 的行數上限。前端的 `LOG_RING` 是顯示上限。2 個常數的值都是 500。
- 只有 `styles.css` 定義設計 token。元件不寫色碼。
- token 的值與久世管理器的深色主題相同。本程式只有深色主題。

## 不變量

### 狀態與 log

- 前端不持有權威狀態。狀態只來自 `list_status` 與 `bot-state` 事件。
- `init` 先訂閱事件。然後 `init` 讀取快照。因此前端不會漏掉事件。
- 每個 bot 的 log 快照只讀取 1 次。之後的 log 來自事件。
- 前端每 100 ms 合併 1 次 log 事件。前端使用 `setTimeout`。視窗隱藏時，`requestAnimationFrame` 會暫停。
- 只有主視窗訂閱 bot 狀態與 log。設定視窗使用 `loadSettings`。

### 視窗大小

- 主視窗的高度是 640 px。沒有開啟右側時，寬度是 420 px。開啟右側時，寬度是 960 px。
- 設定視窗是 420 px × 480 px。

### 使用者提示

- bot 等待自動重開時，清單在狀態後面顯示失敗原因。
- bot 沒有啟動成功時，清單在「已停止」後面顯示原因。
- `needs_restart` 是 true 時，畫面顯示「新設定重開後生效」。「重開」按鈕使用強調色。
- 表單有未儲存的修改時，第一次離開只顯示提示。提示顯示 5 s。使用者在提示消失前再按 1 次，前端才放棄修改。返回、選擇其他 bot、匯入與新增都遵守這個規則。
- 匯入的 exe 已經在清單中時，前端開啟原本的 bot。前端比較 exe 路徑時不分大小寫。
- 移除 bot 需要在 3 s 內按 2 次。
- stderr 的文字使用淡橘色。許多 bot 把一般訊息寫到 stderr。因此前端不把 stderr 當成錯誤。

## 禁止

- 不使用 emoji。
- 不使用原生對話框顯示錯誤。改用 `ToastPop`。
