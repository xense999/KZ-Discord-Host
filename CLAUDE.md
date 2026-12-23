# 久世 Discord Host — AI 入口（先讀我）

本程式是常駐在 Windows 系統匣的 Discord bot 管家。本程式使用 Tauri 2、Vue 3、Pinia 與 Rust。本程式啟動、監看與自動重開多個外部執行檔。本程式只執行 exe。本程式不內建任何語言的執行環境。

> **第一步：讀 [`docs/現況.md`](docs/現況.md)。** 該檔是目前進度、執行方式、已知限制與下一步的唯一真實來源。

## 文件地圖

| 文件 | 職責 |
|------|------|
| [`docs/現況.md`](docs/現況.md) | 目前進度、執行方式、已知限制、下一步。**先讀本檔。** |
| [`docs/架構藍圖.md`](docs/架構藍圖.md) | 整個程式的架構與決策（`決策(日期)` 條目）。 |
| [`docs/術語表.md`](docs/術語表.md) | 領域詞的正式名稱、程式名稱與定義。 |
| [`docs/寫作規範.md`](docs/寫作規範.md) | 所有中文文字的寫作規則。**寫或改文件前先讀。** |
| [`docs/規範.md`](docs/規範.md) | 模組歸屬總表。**改任何模組之前先讀。然後讀該模組的 `docs/規範/<模組名>.md`。** |
| [`docs/任務清單.md`](docs/任務清單.md) | 各階段的完成狀態（checkbox、穩定 ID）。 |
| [`README.md`](README.md) | 給使用者與 bot 作者的說明：安裝、`bot.toml` 規格、AI 接入教學。 |

## 鐵則

`project-conventions` skill 的 `模組化鐵則.md` 是鐵則的本體。動工之前，先讀該檔。本節只列出名稱。

- 單一來源鐵則、防孤兒鐵則、模組化四判準（落位、邊界、抽取、介面窄）、文件鐵則、規範檔結構、trivial 判準。
- 使用繁體中文溝通。程式碼的變數、函式與注解使用英文。
- 所有中文文字遵守 [`docs/寫作規範.md`](docs/寫作規範.md)。使用領域詞之前，先在 [`docs/術語表.md`](docs/術語表.md) 登記。
- 改過文件後，在 commit 之前執行 `python scripts/check_writing.py`，修正到沒有問題。
- 只在使用者說「打包」時打包。發版時使用 `release-profile` skill。

## Agent skills

### Issue tracker

規格與 ticket 是本機的 markdown 檔。這些檔案在 `.scratch/<feature-slug>/`。See `docs/agents/issue-tracker.md`.

### Domain docs

Owned by the `project-conventions` skill (`docs/術語表.md` + `docs/架構藍圖.md`).
