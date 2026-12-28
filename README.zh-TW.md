# IWE — 為你和 AI 代理打造的 Markdown 知識圖譜

<sub>[English](README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [한국어](README.ko.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · [Русский](README.ru.md)</sub>

IWE 能將存放 Markdown 檔案的資料夾轉成知識圖譜，讓你和 AI 代理一起查詢和維護。筆記仍是一般的 Markdown 檔案，可以用 Git 管理版本，也能用任何工具編輯。

你可以使用開源工具、免費的 iWe 應用程式，也可以讓兩者共用同一批筆記：

- **IWE 引擎**就在這個儲存庫中，包括以 Rust 開發的 CLI、MCP 伺服器和語言伺服器。它們在本機執行，無需資料庫。
- **[iWe 應用程式](#瀏覽器和-mac-上的-iwe-應用程式)** 是 Mac 和瀏覽器上的編輯器，內建 AI 代理。它可以離線使用，支援本機模型，也能透過選用的免費帳號同步你的裝置。

無論使用哪一種，代理都能查找過去的決策、沿著連結閱讀相關筆記，並更新專案計畫。

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[在瀏覽器開啟 iWe](https://app.iwe.md/?ref=readme-quickstart) · [下載 Mac 版](https://iwe.md/app/?ref=readme-download) · [連接 AI 代理](#ai-代理) · [安裝 CLI](#快速入門)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="Mac 版 iWe 顯示專案計畫和相互連結的文件" width="820"></a>

找出專案中所有的草稿，不論它們位於哪一層。

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` 表示沿著包含連結往下查找，不限深度。篩選條件會選出檔頭中繼資料（frontmatter）含有 `status: draft` 的筆記。

## 快速入門

**使用 CLI** 即可直接處理本機資料夾裡的 Markdown 檔案。

```bash
brew install iwe-org/iwe/iwe
```

你也可以透過 npm（`npm install -g @iwe-org/iwe`）或 Cargo（`cargo install iwe iwes iwec`）安裝。詳見[安裝指南](https://iwe.md/docs/getting-started/installation/)。

在筆記資料夾中執行以下指令。

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` 會建立 `.iwe/config.toml`。`iwe find --limit 10` 最多列出 10 則筆記。`iwe tree` 會顯示筆記的階層關係。如果沒有包含連結，所有筆記都會顯示在同一層。

## 運作方式

一般的 Markdown 連結就能建立階層關係。以下是上例中的 `project.md`。

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

單獨佔一個段落的連結稱為[包含連結](https://iwe.md/docs/concepts/inclusion-links/)。Plan 和 Decisions 都是 Project 的子筆記。句子中指向 Research 的連結是交叉參照，所以 Research 不會出現在這個專案的樹狀結構中。同一則筆記可以有多個上層節點，無需複製檔案。

[![IWE 說明文件的知識圖譜](docs/docs-index.svg)](docs/feature-visualization.md)

*IWE 說明文件的圖譜，使用 `iwe export` 匯出，再由 Graphviz 排版。[繪製自己的圖譜](docs/feature-visualization.md)。*

在我們的[效能測試](docs/benchmark.md)中，IWE 在筆記型電腦上花了不到一秒，就為 20,000 則筆記建立了圖譜。

[比較 IWE、Marksman、Markdown Oxide、Obsidian 和 zk](https://iwe.md/docs/compare/)。

## AI 代理

將決策、規格和計畫記錄在 Markdown 中，AI 代理就能接續上次的進度。試著提出以下要求。

- 我們對資料儲存做了什麼決定？原因是什麼？
- 請根據今天的決定更新專案計畫。
- 請把身分驗證需求移到獨立的筆記，並確保所有連結仍然有效。

透過 IWE 重新命名筆記時，所有指向該筆記的連結都會更新。使用 `iwe update` 編輯時，代理可以依照[文件結構描述](https://iwe.md/docs/concepts/document-schema/)驗證結果，並指定預計變更的文件或區塊數量。如果數量不符，IWE 會在寫入前停止操作。

### 本機資料夾中的筆記

同一批筆記可搭配 Claude Code、Claude Desktop、Codex、Gemini、Cursor，以及任何支援 [Model Context Protocol](https://modelcontextprotocol.io) 的工具使用。

**Claude Code** — 安裝外掛程式，然後在希望代理記住的每個專案中執行 `/iwe:init`。

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**設定 MCP** — 將 `/absolute/path/to/notes` 換成筆記資料夾的絕對路徑。

```json
{
  "mcpServers": {
    "iwe": {
      "command": "iwec",
      "args": ["--workspace", "/absolute/path/to/notes"]
    }
  }
}
```

若要透過 `npx` 在需要時下載伺服器，請使用 `"command": "npx"`，並在 `"args"` 的開頭加入 `"-y", "@iwe-org/mcp"`。詳見[代理連線指南](https://iwe.md/docs/agentic/)。

<details>
<summary>請能操作終端機的 AI 代理設定 IWE</summary>

```text
請為我的筆記設定 IWE。使用 brew install iwe-org/iwe/iwe、
npm install -g @iwe-org/iwe 或 cargo install iwe iwes iwec 安裝。
在我的筆記資料夾中執行 `iwe init`，然後加入 `iwec` MCP 伺服器，
將 `--workspace` 設為該資料夾的路徑。
說明文件：https://iwe.md/docs/agentic/
```

</details>

### 線上工作區中的筆記

如果你將筆記存放在 iwe.md，每個線上工作區都有自己的 MCP 伺服器，不需要安裝任何東西。若要連接 Claude Code，請將 `your-workspace` 換成你的網址中 `.iwe.md` 之前的部分：

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

接著在 Claude Code 中執行 `/mcp`，選擇 `my-notes` 並登入。你可以決定 Claude 只能讀取筆記，或是也能編輯筆記，並可隨時在帳號頁面中斷連線。詳情請見[線上連線指南](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp)。

## 瀏覽器和 Mac 上的 iWe 應用程式

iWe 是一款區塊編輯器，採用與 CLI 相同的 Rust 引擎。你可以使用 Modern 或 Vim 快速鍵，按 ⌘K 跳到某則筆記或建立指向它的連結。重新命名筆記時，相關連結也會更新。圖表和 Mermaid 圖都會直接顯示在頁面上。兩款應用程式都免費，也都能離線使用。

**瀏覽器版 · [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · 無需安裝 · 可選擇是否登入

你可以從空白工作區、範本或存放 Markdown 檔案的資料夾開始。筆記會儲存在瀏覽器中。登入後可使用雲端儲存與同步功能，也能將筆記發佈至 `<name>.iwe.pub`。你隨時都能匯出 ZIP 壓縮檔。

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="Safari 中的 iWe：依階段統計功能的圖表，下方是相互連結的筆記清單" width="820"></a>

**Mac 版 · [下載 DMG](https://iwe.md/app/?ref=readme-download)** · macOS 15 或以上版本 · 可離線編輯你自己的資料夾 · 支援本機模型 · 同步帳號可選用

這款以 SwiftUI 開發的原生應用程式會直接編輯原始檔案，其他工具仍可使用同一個資料夾。你可以即時查看 Claude Code 或 Codex 如何編輯開啟中的文件，也能一次復原代理在該次執行中所做的所有變更。

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="Mac 版 iWe 開啟一篇功能筆記，標題上方顯示其屬性" width="820"></a>

### 與代理一起寫作

請代理撰寫摘要、計畫或圖表，它會直接寫進你的筆記。代理工作時，你可以繼續在同一則筆記中輸入。在 Mac 上，如果你們修改了相同的文字，會保留你的修改，代理的修改則會另外保存，供你檢視。

- **內建的 iWe 代理**需要免費帳號，但不需要 API 金鑰。目前在每月額度內免費。在瀏覽器中，它會在線上工作區裡運作。
- **自己的金鑰或本機模型**：在 Mac 上，你可以連接 Anthropic、OpenAI 或 OpenRouter，也可以用 Ollama 或 LM Studio 執行模型。
- **Claude Code、Codex 或 Antigravity**：在 Mac 上，可以沿用現有的登入，直接使用你已有的代理。

### 同步你的裝置

同步功能可自由選用，而且免費。將 Mac 上的資料夾連結到線上工作區後，變更就會雙向同步。在 Mac 和瀏覽器中開啟同一則筆記，只要 Mac 應用程式已開啟自動儲存，你在一邊輸入的內容就會即時出現在另一邊。

免費帳號包含三個線上工作區，每個 100 MB。圖片和其他附件目前還不會同步，同步也沒有端對端加密。[了解同步的運作方式](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync)。

**[前往 iwe.md 查看更多螢幕截圖和影片 →](https://iwe.md/app/?ref=readme-video#videos)**

## 工作區範本

範本提供工作區起始所需的文件、結構描述、工作區設定，以及代理使用的指示和技能。每個範本都是一般的 Markdown 儲存庫，使用前可以先檢視內容。

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — 由程式開發代理維護的軟體專案知識庫，將產品資訊、規格、計畫、錯誤、版本發佈和經驗整理成圖譜。
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — 供行銷代理使用的活動紀錄，包含 67 個發佈管道、一套 CRM 系統、貼文、回覆和潛在客戶資料。
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — 將馬可・奧理略、馬基維利和尼采的著作整理成一張圖譜，涵蓋 843 個段落和 331 個概念，其中 42 個概念可以在三本書中一路追溯。

複製範本的 Git 儲存庫後，就能在該資料夾中使用 CLI 或編輯器。也可以直接在 iWe 中開始。在[瀏覽器](https://app.iwe.md/?ref=readme-templates)選擇 **New workspace…**，在 Mac 上選擇 File ▸ New Workspace from Template…。如需更多範本或想提交自己的範本，請參閱[範本目錄](https://github.com/iwe-org/templates)。

## CLI

| 指令 | 功能 |
|---|---|
| `find` | 以模糊搜尋和全文搜尋查找並依相關性排序，還可依 frontmatter 和圖譜中的關係篩選 |
| `retrieve` | 一次取得文件及其連結的相關內容 |
| `tree` | 從任意起點顯示階層結構 |
| `update` | 修改 frontmatter 和指定區塊，寫入前先檢查變更 |
| `schema` | 推斷知識庫的結構描述，或依據結構描述驗證文件 |

取得一項決策，查看哪一則筆記包含它。

`````console
$ iwe retrieve -k storage
````markdown #storage
---
title: Storage
frontmatter:
  status: draft
includedBy:
- key: decisions
  title: Decisions
---

# Storage
````
`````

完整的指令清單包含 `new`、`extract`、`inline`、`rename`、`delete`、`squash`、`stats`、`normalize`、`export` 等，詳見 [CLI 參考文件](https://iwe.md/docs/cli/)。本儲存庫也提供[工作流程範例](docs/cli-workflows.md)。

## 編輯器整合

IWE 的 Markdown 語言伺服器支援導覽、反向連結、自動完成和格式化，重新命名筆記時還會自動更新連結。

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## 參與專案

已有專案採用 IWE 作為代理的記憶後端或其他工具的圖譜層。歡迎查看[持續更新的清單](https://github.com/iwe-org/iwe/discussions/362)並加入你的專案，讓我們知道哪些地方不能破壞。目前支援透過 CLI 和 MCP 伺服器整合。

歡迎在 [Discussions](https://github.com/iwe-org/iwe/discussions) 提問、反映使用上的困難或分享使用經驗。你也可以回報[錯誤](https://github.com/iwe-org/iwe/issues)或協助改善[說明文件](docs/)。

如果 IWE 對你有幫助，請給專案一顆星，讓更多人發現它。

**社群：** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## 授權條款

這個儲存庫中的引擎、CLI、語言伺服器和 MCP 伺服器皆為開源軟體，採用 [Apache License 2.0](LICENSE-APACHE) 授權。Mac 和瀏覽器版 iWe 應用程式可免費使用，但不開源。
