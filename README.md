# 久世 Discord Host

![Tauri](https://img.shields.io/badge/Tauri-2-blue) ![Vue](https://img.shields.io/badge/Vue-3-42b883) ![Rust](https://img.shields.io/badge/Rust-orange)

替你顧著 Discord bot 的小管家：開機自己在系統匣待命，把登記過的 bot 一隻一隻拉起來，當掉了就自動重開。

## 功能

- 一個視窗管所有 bot（`綠燈是開著、紅燈是沒開，有問題會直接寫在名稱下面`）
- 開機自動啟動（`登入 Windows 後直接收在系統匣；有 bot 因為設定沒填好而沒啟動時，才會跳出視窗`）
- 每隻 bot 各自的「開啟程式時自動啟動」（`程式一開就把它拉起來`）
- 當掉自動重開（`等 3 秒、6 秒、12 秒……越常當等越久，最多 5 分鐘；穩定跑滿 60 秒就重新計算`）
- 一直開不起來會通知（`連續失敗 5 次跳一次 Windows 通知並寫出原因，之後繼續自動重試；不想收可以關掉`）
- 設定填錯會先擋下（`沒填或格式不對就不啟動，直接告訴你是哪一項；自動重試期間改好設定，會馬上再試一次`）
- 手動停止就不重開（`按了「停止」的 bot 會一直停著，直到你再按「啟動」`）
- 連同子程序一起收乾淨（`停止、重開或結束本程式時，bot 自己開出來的程式也一起關掉，不留殘影`）
- 即時紀錄（`每隻 bot 的輸出即時顯示；中文輸出不會變亂碼，也不會讓紀錄中斷`）
- 紀錄寫檔（`每隻 bot 一個 .log，超過 5 MB 自動換新檔、保留三份`）
- 要填什麼自動列出來（`選 bot 的 exe 就好，要填的設定由 bot 附的 bot.toml 決定，還會自己分類`）
- token 一律遮住（`環境變數的值平常只顯示圓點，按「顯示」才看得到`）
- 關閉收進系統匣（`按 X 只是收起來，bot 繼續跑；對系統匣圖示按右鍵「結束」才會全部停止`）
- 設定檔壞掉會先備份（`讀不到時以空白設定啟動，原檔另存一份，不會被覆蓋掉`）

## 系統需求

- Windows 10 / 11
- bot 必須是**執行檔（.exe）**。本程式不內建 Python、Node.js 等執行環境，
  還不是 exe 的 bot 請看下方〈[讓 AI 把你的 bot 轉成可以掛的版本](#讓-ai-把你的-bot-轉成可以掛的版本)〉

## 下載安裝

從 [GitHub Releases](../../releases) 下載最新版本的 `.exe` 安裝檔。

用過舊版「KZ Bot Host」的話，第一次開啟會自動把舊的 bot 與 token 搬過來、開機自啟也會換成新的；
**舊版請自己到「設定 → 應用程式」解除安裝**，兩個同時開會把同一隻 bot 跑兩份。

## 使用方式

:small_orange_diamond:**加入 bot** `主畫面下方的「匯入」和「新增」`

1. 「匯入」選附有 `bot.toml` 的資料夾；「新增」直接選 bot 的 exe
2. 要填的設定會自動列出來；左邊是分類，紅色數字是還要填幾項（`設定超過 8 項時，上面會多出搜尋欄和「只看要填的」`）
3. Discord 的頻道可以直接貼連結，會自動取出 ID
4. 填好按「加入並啟動」；還沒填完也可以先按「加入」，之後再補
5. bot 沒有附 `bot.toml` 的話，到「程式」分類按「新增變數」自己填（例如 `DISCORD_TOKEN`）
6. 同一個 exe 再選一次，會展開原本那隻 bot，不會變成兩隻

:small_orange_diamond:**看狀態、啟動和停止** `主畫面的卡片`

1. 綠燈會呼吸＝開著；紅燈＝沒開；名稱下面有紅字＝有問題要處理
2. 點一張卡片，視窗往右展開，右邊有「啟動／停止」和「重開」，標題下面可以切換要不要「開啟程式時自動啟動」，右下角的齒輪是這隻 bot 的設定；再點同一張就收回去
3. 下面是即時紀錄（`最新的在最上面`），出錯的行是紅字；完整的檔案在「程式設定」的紀錄資料夾

:small_orange_diamond:**改 bot 的設定** `點開卡片後，右下角的齒輪`

1. 改好按「儲存」；bot 正在跑的話按鈕會變成「儲存並重開」，按下去就換成新設定
2. 「程式」分類可以改顯示名稱、執行檔；啟動參數收在「進階」（`有空格的參數用 "雙引號" 包起來`）
3. bot 更新後多了新的設定，會標上「新增」；bot 不再使用的設定，空的會自動拿掉、填過的會留著
4. 改到一半要關掉，會先問你要不要放棄
5. 不要這隻 bot 了，按設定視窗左下角的「移除這隻 bot」，再按「確定」（`bot 的檔案不會刪`）

:small_orange_diamond:**程式設定** `左上角的齒輪`

1. 開機時開啟本程式：打開後登入 Windows 就會在系統匣待命
2. bot 一直失敗時通知我：不想收通知就關掉
3. 紀錄資料夾：按「開啟」直接打開存紀錄的資料夾
4. 設定檔：所有 bot 的設定（含 token）都在這個檔，換電腦可以複製過去，bot 放的位置不同時要重新選執行檔

:small_orange_diamond:**`bot.toml` 格式** `放在 bot 的資料夾，告訴本程式這隻 bot 要填什麼`

```toml
name = "臨時語音"                   # 必填：顯示名稱
exe = "voice-bot.exe"              # 必填：執行檔，相對於這個資料夾
autostart = true                   # 選填：自動啟動，預設 true
args = []                          # 選填：啟動參數，例如 ["--config", "bot.json"]
cwd = "."                          # 選填：bot 的工作目錄，預設就是這個資料夾

[[env]]                            # 每個需要的環境變數一段，可以重複
name = "DISCORD_TOKEN"             # 必填：環境變數的名稱
label = "Discord token"            # 畫面上顯示的名稱
type = "secret"                    # 類型，見下表
group = "連線"                      # 分類，會變成設定視窗左邊的一項
description = "在 Discord Developer Portal 取得"

[[env]]
name = "TRIGGER_CHANNEL_ID"
label = "觸發頻道"
type = "id"
group = "頻道"
description = "進入這個語音頻道後開一個新頻道"

[[env]]
name = "DEFAULT_LIMIT"
label = "預設人數上限"
type = "number"
group = "功能"
default = 0                        # 有預設值就不是必填
min = 0
max = 99
unit = "人"
```

| `type` | 畫面上是 | bot 收到的值 |
|---|---|---|
| `text`（預設） | 輸入框 | 文字 |
| `secret` | 遮住的輸入框（`不能寫預設值`） | 文字 |
| `id` | 輸入框，可以貼 Discord 連結 | 17～20 位數字 |
| `number` | 數字輸入框，可加 `min`、`max`、`unit` | 整數 |
| `toggle` | 開關 | `true` 或 `false` |
| `choice` | 選項按鈕，用 `options = ["甲", "乙"]` 列出 | 選到的那一個 |

- **每個設定都要寫 `group`**，沒寫的會全部擠在「其他」。常用的分類：連線、頻道、身分組、功能、通知
- 分類照第一次出現的順序排；「程式」是本程式自己用的，不要拿來當分類
- 可以不填、又沒有預設值的設定，加一行 `required = false`
- bot 改版多了設定，把新的 `bot.toml` 放進去就好，使用者原本填的值會保留

## 讓 AI 把你的 bot 轉成可以掛的版本

手上的 Discord bot 如果是 Python 腳本、Node.js 專案，或是 token 直接寫在程式碼／`.bat` 裡，
本程式沒辦法直接掛。把下面這整段連同 bot 的原始碼一起丟給 AI（Claude、ChatGPT 都可以），
它會幫你改成「一個 exe＋一份 bot.toml」，改完就能按「匯入」接上，要填的設定也會自己分好類。

**步驟**

1. 把 bot 的整個專案資料夾（或主要的程式檔）交給 AI
2. 複製下面方框裡的整段文字貼給它
3. 照 AI 的說明 build 出 exe，確認資料夾裡有 exe 和 `bot.toml`
4. 回到本程式按「匯入」選那個資料夾，填好設定、按「加入並啟動」，看紀錄確認上線
5. **舊的 token 如果曾經寫在程式碼或 .bat 裡、上傳過任何地方，請到 Discord Developer Portal 重新產生一組**

````text
請幫我把這個 Discord bot 改成能被「久世 Discord Host」掛載的版本。

久世 Discord Host 是一個 Windows 常駐程式，它只做這幾件事：
用指定的環境變數啟動一個 .exe、即時讀取它的 stdout/stderr、它結束了就自動重新啟動。
它不會安裝或提供 Python、Node.js 等任何執行環境。

請照下面的要求修改，並在最後告訴我怎麼 build：

1. 產出單一可執行檔（.exe），在沒有裝任何開發環境的 Windows 10/11 上能直接執行。
   - 首選：改寫成 Rust（serenity 或 poise），`cargo build --release` 產出一個 exe、不需要其他檔案。
   - 次選：保留原本的語言，但打包成單一 exe
     （Python 用 PyInstaller `--onefile`、Node.js 用 `pkg` 或 Node 的 single executable application）。
   - 功能、指令名稱、回覆文字請維持跟原本一樣。

2. 所有機密（Discord token、API key、資料庫密碼）一律改成從「環境變數」讀取，
   不可以寫死在程式碼、設定檔或 .bat 裡。
   例：Python `os.environ["DISCORD_TOKEN"]`、Node `process.env.DISCORD_TOKEN`、Rust `std::env::var("DISCORD_TOKEN")`。
   使用者會想自己調的東西（頻道 ID、身分組 ID、人數上限、功能開關、固定文字）也一併改成環境變數。
   少了必要的環境變數時，印出清楚的錯誤訊息並以非 0 的 exit code 結束。

3. 在前景一直執行到被關掉為止：
   - 不要自己轉背景、不要自己註冊開機啟動、不要開新的主控台視窗。
   - 不要自己寫「當掉自動重啟」的迴圈，這件事由久世 Discord Host 負責。
   - 不需要 Flask / HTTP 保活伺服器，也不要依賴 Render、Replit 之類平台專用的環境變數。

4. 所有輸出寫到 stdout / stderr，而且每一行即時送出
   （Python 請用 `print(..., flush=True)` 或設定 `PYTHONUNBUFFERED=1`），
   錯誤寫到 stderr。久世 Discord Host 會即時顯示並寫成紀錄檔。

5. 程式需要讀的檔案（資料、設定、資料庫）請用「exe 所在的資料夾」當基準找，
   不要假設目前的工作目錄在別的地方。

6. 在 exe 所在的資料夾放一份 `bot.toml`。久世 Discord Host 會照這個檔案畫出設定畫面，
   所以程式讀取的「每一個」環境變數都要列一段 `[[env]]`，而且都要寫 name、label、type、group：
   - label：給一般人看的中文名稱；description：一句話說明填了會怎樣。
   - type：text（文字）、secret（token、密碼）、id（Discord 的頻道、身分組或使用者 ID）、
     number（整數，可加 min、max、unit）、toggle（開關，程式收到 true 或 false）、
     choice（多選一，用 options = ["甲", "乙"] 列出）。
   - group：這個設定的分類，會變成設定畫面左邊的一項。優先用：連線、頻道、身分組、功能、通知；
     都不適合才自己取一個短的中文名稱，不要用「程式」和「其他」。同一類的放在一起、連線放最前面。
   - 有合理預設值的寫 default；可以不填的寫 required = false；secret 不可以寫 default。

   name = "<bot 名稱>"
   exe = "<exe 檔名>.exe"
   autostart = true

   [[env]]
   name = "DISCORD_TOKEN"
   label = "Discord token"
   type = "secret"
   group = "連線"
   description = "在 Discord Developer Portal 取得"

   [[env]]
   name = "LOG_CHANNEL_ID"
   label = "紀錄頻道"
   type = "id"
   group = "頻道"
   required = false
   description = "bot 在這個頻道留下紀錄，不填就不留"

7. 最後用條列告訴我：
   - build 的指令，以及 exe 會產生在哪裡
   - 需要哪些環境變數、各是什麼、分在哪一類
   - 發佈時資料夾裡要放哪些檔案
````

## 免責聲明

本軟體**不是** Discord Inc. 所開發的官方程式，與其無任何關聯。

- bot 的 token 以**明文**存在本機的設定檔（`%APPDATA%\KZ Discord Host\config.json`），不會上傳到任何地方；請自行保管好這台電腦與這個檔案。
- 本程式只負責啟動與監看你指定的執行檔，bot 本身的行為由 bot 作者負責。
- 因使用本工具導致的任何損失，作者概不負責。

## 貢獻者

- [久世](https://github.com/xense999) — 作者
- [Claude](https://claude.ai) — AI 協作開發

---

## 開發

```powershell
npm install
npm run tauri dev     # dev server 固定 1460 埠（1420 是久世登入器）
npm run build         # vue-tsc 型別檢查 + 前端打包
cargo test            # 在 src-tauri 底下跑，後端的監看、紀錄、設定檔與 bot.toml
```

每個模組的 owner 程式與契約文件在 [`docs/規範.md`](docs/規範.md)，那張表是唯一來源。
起手看三支就夠：`src-tauri/src/supervisor.rs`（啟動／停止／自動重開的唯一權威）、
`src/stores/bots.ts`（前端狀態與頁面切換）、`src/styles.css`（全站唯一的樣式來源，底色與青綠強調色沿用 v1.0.0，只有深色）。

幾條鐵則：

- **每次啟動 bot 都開一個自己的 Job Object**，停止＝關掉它，bot 開出來的子程序才會一起結束。
- **bot 的輸出以原始位元組讀**，不是 UTF-8 就用系統碼頁解；一行解不開就停止讀取的話，bot 會卡在寫入。
- **視窗一律在 `tauri.conf.json` 宣告、關閉一律 `hide`**（主視窗收進系統匣、設定視窗下次重用）。
- **dev 版不動開機自啟的舊登錄項**；要驗 dev 請另給一份 `APPDATA`，別讓它搬走安裝版的資料。

## 發版

目前**還沒有** CI，安裝檔要在本機 build：

```powershell
npm run tauri build   # 產物在 src-tauri/target/release/bundle/
```

注意：`productName` 是中文，GitHub Release 上傳時會把檔名裡的中文砍掉，
上傳前請先把安裝檔改成英文檔名（例如 `KuZe-Discord-Host_<版號>_x64-setup.exe`）。
