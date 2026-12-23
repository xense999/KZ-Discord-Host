# 前端（store 與 UI） — 模組規範（2026-12-23）

> 本檔是本模組契約的唯一 owner。建立本檔後，在 `docs/規範.md` 歸屬總表的規範檔欄填入本檔的路徑。


## 公開介面

### store

- Pinia store `useBotsStore` 持有 bot 清單、狀態、log、目前的頁面與訊息。
- `init` 供主視窗使用。`initBotWindow` 供 bot 視窗使用。`loadPrefs` 與 `savePrefs` 供設定視窗使用。

### 視窗與元件

- `main.ts` 依視窗的 label 選擇 `App.vue`、`BotWindow.vue` 或 `SettingsWindow.vue`。
- `App.vue` 是主視窗。`SideNav` 是左側的導覽列。`BotPage` 顯示一個 bot。`LogCard` 顯示紀錄。
- `BotWindow.vue` 用來加入 bot 與修改 bot 的設定。`EnvRow` 顯示一個環境變數。
- `SettingsWindow.vue` 是程式設定。
- `SaveBar` 是 2 個設定視窗共用的底部按鈕列。
- `AppTitlebar`、`AppTooltip` 與 `ToastPop` 是所有視窗共用的元件。
- `status.ts` 產生狀態文字與分組。`args.ts` 分割與合併啟動參數。`scale.ts` 抵銷 Windows 的文字縮放。
- `types.ts` 集中所有型別。這些型別與 Rust 的型別對應。

## 單一來源

- 只有 store 呼叫 IPC。視窗之間的事件、選檔對話框與視窗 API 是例外。元件可以直接使用這 3 種 API。
- `RING_CAPACITY`（Rust）決定 log 的行數上限。前端的 `LOG_RING` 是顯示上限。2 個常數的值都是 500。
- 只有 `styles.css` 定義設計 token。元件不寫色碼。
- token 的值與久世管理器的訂閱深色相同。本程式只有深色主題。

## 不變量

### 狀態與 log

- 前端不持有權威狀態。狀態只來自 `list_status` 與 `bot-state` 事件。
- `init` 先訂閱事件。然後 `init` 讀取快照。因此前端不會漏掉事件。
- 前端每 100 ms 合併 1 次 log 事件。前端使用 `setTimeout`。視窗隱藏時，`requestAnimationFrame` 會暫停。

### 位置固定

- 內容的數量改變時，元件的位置與寬度不變。
- 捲動條的空間永遠存在。捲動條的寬度是 `--scrollbar`。使用 `.scroll` 的元件從自己的右側留白扣除 `--scrollbar`。
- 「加入 bot」、「全部紀錄」與「程式設定」固定在導覽列底部。
- bot 頁面的 3 個按鈕固定是「設定」、「重開」，以及「停止」或「啟動」。不能使用的按鈕變淡。該按鈕仍然占住位置。
- 卡片內容的左右留白都是 18 px。
- `.scratch/preview/measure.py` 量測這些位置。

### bot 視窗

- 左側固定顯示分類。分類來自環境變數的 `group`。分類依照第一次出現的順序排列。
- 沒有 `group` 的變數與手動新增的變數屬於「其他」。最後一個分類是「程式」。
- 環境變數超過 8 個時，視窗顯示搜尋欄與「只看要填的」。
- 分類有需要修正的變數時，分類右側顯示紅色數量。視窗先開啟第一個有紅色數量的分類。

### 使用者提示

- 導覽列依「要處理」、「執行中」與「已停止」分組。
- 有未儲存的修改時，關閉視窗會先詢問使用者。
- 移除 bot 需要確認 1 次。
- 選擇的 exe 已經在清單中時，前端開啟原本的 bot。前端比較 exe 路徑時不分大小寫。
- 修改執行中的 bot 時，儲存按鈕顯示「儲存並重開」。

## 禁止

- 不使用 emoji。
- 不使用原生對話框顯示錯誤。改用 `ToastPop`。
- 不在主視窗內顯示設定表單。改用獨立視窗。
