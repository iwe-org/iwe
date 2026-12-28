# IWE：为你和 AI 智能体准备的 Markdown 知识图谱

<sub>[English](README.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · [Русский](README.ru.md)</sub>

IWE 把一个 Markdown 文件夹变成你和 AI 智能体可以共同检索和维护的知识图谱。你的笔记始终是普通的 Markdown 文件，可以放进 Git，用任何工具编辑。

你可以使用开源工具、免费的 iWe 应用，也可以让两者共用同一批笔记：

- **IWE 引擎**就在本仓库中，包括用 Rust 编写的 CLI、MCP 服务器和语言服务器。它们在本地运行，无需数据库。
- **[iWe 应用](#浏览器和-mac-上的-iwe-应用)** 是 Mac 和浏览器上的编辑器，内置智能体。它可以离线使用，支持本地模型，还可以通过可选的免费账户同步你的设备。

无论用哪种方式，智能体都能查找过去的决策，沿链接阅读相关笔记并更新项目计划。

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[在浏览器中打开 iWe](https://app.iwe.md/?ref=readme-quickstart) · [下载 Mac 版](https://iwe.md/app/?ref=readme-download) · [连接 AI 智能体](#ai-智能体) · [安装 CLI](#快速开始)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="Mac 版 iWe 展示项目计划和相互链接的文档" width="820"></a>

找出项目下所有层级的草稿。

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` 表示沿包含链接向下查找，不限深度。过滤条件会选出 frontmatter 中带有 `status: draft` 的笔记。

## 快速开始

**使用 CLI** 可以直接处理本地文件夹中的 Markdown 文件。

```bash
brew install iwe-org/iwe/iwe
```

也可以通过 npm（`npm install -g @iwe-org/iwe`）和 Cargo（`cargo install iwe iwes iwec`）安装；参见[安装指南](https://iwe.md/docs/getting-started/installation/)。

在笔记文件夹中运行以下命令。

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` 创建 `.iwe/config.toml`。`iwe find --limit 10` 最多列出 10 篇笔记，`iwe tree` 展示它们的层级关系。如果没有包含链接，所有笔记都会显示在同一层。

## 工作原理

普通的 Markdown 链接就能构建层级关系。下面是上例中的 `project.md`。

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

单独占一段的链接是[包含链接](https://iwe.md/docs/concepts/inclusion-links/)。Plan 和 Decisions 是 Project 的子笔记。正文中指向 Research 的链接是交叉引用，因此 Research 不会出现在这棵项目树中。一篇笔记可以有多个父节点，无需复制文件。

[![以图谱呈现的 IWE 自身文档](docs/docs-index.svg)](docs/feature-visualization.md)

*IWE 文档图谱，由 `iwe export` 导出并用 Graphviz 布局。[绘制你自己的图谱](docs/feature-visualization.md)。*

在我们的[基准测试](docs/benchmark.md)中，IWE 在笔记本电脑上为 20,000 篇笔记构建图谱用时不到一秒。

[IWE 与 Marksman、Markdown Oxide、Obsidian 和 zk 的对比](https://iwe.md/docs/compare/)。

## AI 智能体

把决策、规格和计划保存在 Markdown 中，智能体就能接着上次的工作继续。可以这样问它：

- 关于存储我们做了什么决定，为什么？
- 根据今天的决定更新项目计划。
- 把认证需求移到单独的笔记中，并保持所有链接有效。

通过 IWE 重命名笔记，指向它的所有链接都会更新。使用 `iwe update` 编辑时，智能体可以根据[文档模式](https://iwe.md/docs/concepts/document-schema/)校验结果，并指定预计修改的文档数或块数。如果数量不符，IWE 会在写入前停止操作。

### 本地文件夹中的笔记

同一批笔记可用于 Claude Code、Claude Desktop、Codex、Gemini、Cursor，以及任何支持 [Model Context Protocol](https://modelcontextprotocol.io) 的工具。

**Claude Code** —— 安装插件，然后在任何你希望它记住的项目中运行 `/iwe:init`：

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**配置 MCP** —— 将 `/absolute/path/to/notes` 替换为笔记文件夹的绝对路径。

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

如果想用 `npx` 按需获取服务器，请使用 `"command": "npx"`，并在 `"args"` 开头加上 `"-y", "@iwe-org/mcp"`。更多内容见[智能体连接指南](https://iwe.md/docs/agentic/)。

<details>
<summary>让能使用终端的智能体配置 IWE</summary>

```text
为我的笔记设置 IWE：安装它（brew install iwe-org/iwe/iwe、
npm install -g @iwe-org/iwe 或 cargo install iwe iwes iwec），在我的笔记目录中
运行 `iwe init`，然后添加 `iwec` MCP 服务器，并用 `--workspace` 指向该文件夹。
文档：https://iwe.md/docs/agentic/
```

</details>

### 在线工作空间中的笔记

如果你把笔记存放在 iwe.md，每个在线工作空间都有自己的 MCP 服务器，无需安装任何东西。要连接 Claude Code，请把 `your-workspace` 替换为你的地址中 `.iwe.md` 之前的部分：

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

然后在 Claude Code 中运行 `/mcp`，选择 `my-notes` 并登录。你可以决定 Claude 只能读取笔记，还是也能编辑笔记，并可随时在账户页面断开连接。详见[在线连接指南](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp)。

## 浏览器和 Mac 上的 iWe 应用

iWe 是一款块编辑器，基于与 CLI 相同的 Rust 引擎构建。可以使用 Modern 或 Vim 快捷键，按 ⌘K 跳转到某篇笔记或链接到它。重命名笔记会更新指向它的链接。图表和 Mermaid 图直接在页面中渲染。两款应用都免费，并且可以离线使用。

**在浏览器中：[app.iwe.md](https://app.iwe.md/?ref=readme-web)** · 无需安装 · 登录可选

可以从空白工作空间、模板或一个 Markdown 文件夹开始。笔记保存在你的浏览器中；登录后可以使用云端存储、同步，并发布到 `<name>.iwe.pub`。随时可以导出为 zip。

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="Safari 中的 iWe：按阶段统计功能的图表，下方是相互链接的笔记列表" width="820"></a>

**在 Mac 上：[下载 DMG](https://iwe.md/app/?ref=readme-download)** · macOS 15 或更高版本 · 离线编辑你自己的文件夹 · 支持本地模型 · 同步账户可选

原生 SwiftUI 应用直接编辑文件，因此你的其他工具可以继续使用同一个文件夹。你可以实时查看 Claude Code 或 Codex 如何编辑当前文档，也可以一次撤销智能体在本次运行中所做的所有修改。

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="Mac 版 iWe 打开一篇功能笔记，标题上方显示其属性" width="820"></a>

### 与智能体一起写作

让智能体写摘要、计划或图表，它会直接写进你的笔记。它工作时，你可以继续在同一篇笔记中输入。在 Mac 上，如果你们修改了相同的文字，会保留你的修改，智能体的修改则会另外保存，供你查看。

- **内置的 iWe 智能体**需要免费账户，但不需要 API 密钥。目前在每月限额内免费。在浏览器中，它在在线工作空间里工作。
- **自己的密钥或本地模型**：在 Mac 上，可以连接 Anthropic、OpenAI 或 OpenRouter，也可以用 Ollama 或 LM Studio 运行模型。
- **Claude Code、Codex 或 Antigravity**：在 Mac 上，可以用现有的登录直接使用你已有的智能体。

### 同步你的设备

同步是可选的，而且免费。把 Mac 上的文件夹关联到在线工作空间，更改就会双向同步。在 Mac 和浏览器中打开同一篇笔记，只要 Mac 应用开启了自动保存，你在一边输入的内容就会实时出现在另一边。

免费账户包含三个在线工作空间，每个 100 MB。图片和其他附件暂不支持同步，同步也没有端到端加密。[了解同步的工作方式](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync)。

**[更多截图和视频，见 iwe.md →](https://iwe.md/app/?ref=readme-video#videos)**

## 工作空间模板

模板是整个工作空间的起始内容：文档、模式、工作空间配置，以及智能体运行时使用的指令和技能。每个模板都是一个普通的 Markdown 仓库，使用前可以先阅读。

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) —— 由你的编程智能体维护的软件项目知识库：产品、规格说明、计划、缺陷、发布和经验，组织成一张图谱。
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) —— 为营销智能体准备的活动记忆：67 个发布渠道、一个 CRM、帖子、回复和线索。
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) —— 马可·奥勒留、马基雅维利和尼采组成的一张图谱：843 个段落和 331 个概念，其中 42 个贯穿全部三本书。

使用方法：克隆模板的仓库，用 CLI 或编辑器在该文件夹中工作；或者在 iWe 中开始：[浏览器](https://app.iwe.md/?ref=readme-templates)中选择 **New workspace…**，Mac 上选择 File ▸ New Workspace from Template…。更多模板以及如何提交你自己的模板，见[模板注册表](https://github.com/iwe-org/templates)。

## CLI

| 命令 | 作用 |
|---|---|
| `find` | 模糊搜索和全文搜索并按相关性排序，还可按 frontmatter 和图谱关系筛选 |
| `retrieve` | 一次调用取回一篇文档及其关联上下文 |
| `tree` | 从任意起点显示层级结构 |
| `update` | 修改 frontmatter 和指定块，并在写入前进行检查 |
| `schema` | 推断知识库的模式，或据此校验文档 |

获取一项决策，查看哪篇笔记包含它。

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

完整的命令集——`new`、`extract`、`inline`、`rename`、`delete`、`squash`、`stats`、`normalize`、`export` 等——见 [CLI 参考](https://iwe.md/docs/cli/)，本仓库中还有[工作流示例](docs/cli-workflows.md)。

## 编辑器集成

IWE 的 Markdown 语言服务器支持导航、反向链接、自动补全和格式化，重命名笔记时还会自动更新链接。

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## 参与进来

已经有项目构建在 IWE 之上，把它用作智能体记忆后端或其他工具的图谱层：参见这份[持续更新的列表](https://github.com/iwe-org/iwe/discussions/362)，也欢迎加上你的项目，让我们知道哪些地方不能破坏。CLI 和 MCP 服务器是目前受支持的集成方式。

欢迎在 [Discussions](https://github.com/iwe-org/iwe/discussions) 中提问、反馈不完善之处，或分享你的使用案例。你也可以报告 [bug](https://github.com/iwe-org/iwe/issues)，或帮助改进[文档](docs/)。

如果 IWE 对你有用，点一个 star 能帮助更多人发现它。

**社区：** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## 许可证

本仓库中的引擎、CLI、语言服务器和 MCP 服务器均为开源软件，采用 [Apache License 2.0](LICENSE-APACHE) 许可。Mac 和浏览器版 iWe 应用可免费使用，但不开源。
