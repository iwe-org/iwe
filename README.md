# IWE: a Markdown knowledge graph for you and your AI agents

<sub>**English** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · [Русский](README.ru.md)</sub>

IWE turns a folder of Markdown files into a knowledge graph you and your AI agents can search and maintain together. Your notes stay ordinary Markdown files you can keep in Git and edit with any tool.

Use the open-source tools, the free iWe app, or both on the same notes:

- **The IWE engine** is this repository: a CLI, an MCP server and a language server, written in Rust. They run locally without a database.
- **[The iWe app](#iwe-apps-browser-and-mac)** is an editor for Mac and the browser, with an agent built in. It works offline, supports local models, and can sync your devices through an optional free account.

Either way, your agent can find past decisions, follow links to related notes, and update a project plan.

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[Open iWe in your browser](https://app.iwe.md/?ref=readme-quickstart) · [Download for Mac](https://iwe.md/app/?ref=readme-download) · [Connect an AI agent](#ai-agents) · [Install the CLI](#quick-start)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="iWe for Mac showing project plans and connected documents" width="820"></a>

Find every draft in a project, even several levels deep.

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` follows inclusion links to any depth. The filter selects notes with `status: draft` in their frontmatter.

## Quick start

**Use the CLI** to work in a local folder of Markdown files.

```bash
brew install iwe-org/iwe/iwe
```

Also on npm (`npm install -g @iwe-org/iwe`) and Cargo (`cargo install iwe iwes iwec`). See the [installation guide](https://iwe.md/docs/getting-started/installation/).

Run these commands in your notes folder.

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` creates `.iwe/config.toml`. `iwe find --limit 10` lists up to ten notes. `iwe tree` shows their hierarchy. If your notes have no inclusion links, they appear at the same level.

## How it works

The hierarchy comes from ordinary Markdown links. Here's `project.md` from the example above.

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

A link in its own paragraph is an [inclusion link](https://iwe.md/docs/concepts/inclusion-links/). Plan and Decisions are children of Project. The inline link to Research is a cross-reference, so Research stays out of the project tree. A note can have several parents without duplicating the file.

[![The documents of IWE's own documentation as a graph](docs/docs-index.svg)](docs/feature-visualization.md)

*IWE's documentation graph, exported with `iwe export` and laid out by Graphviz. [Draw your own](docs/feature-visualization.md).*

In our [benchmark](docs/benchmark.md), IWE built a graph of 20,000 notes in under a second on a laptop.

[Compare IWE with Marksman, Markdown Oxide, Obsidian, and zk](https://iwe.md/docs/compare/).

## AI agents

Keep decisions, specs and plans in Markdown so your agent can pick up where it left off. Try asking it:

- What did we decide about storage, and why?
- Update the project plan with today's decisions.
- Move the authentication requirements into their own note and keep every link working.

Rename a note through IWE and every link to it is updated. For edits with `iwe update`, your agent can check the result against a [document schema](https://iwe.md/docs/concepts/document-schema/) and specify how many documents or blocks it expects to change. If the counts differ, IWE stops before writing.

### Notes in a local folder

The same notes work with Claude Code, Claude Desktop, Codex, Gemini, Cursor, and any tool that supports the [Model Context Protocol](https://modelcontextprotocol.io).

**Claude Code** — install the plugin, then run `/iwe:init` in any project you want remembered:

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**MCP setup** — Replace `/absolute/path/to/notes` with the absolute path to your notes folder.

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

To fetch the server on demand with `npx`, use `"command": "npx"` and put `"-y", "@iwe-org/mcp"` at the start of `"args"`. More in the [agent connection guide](https://iwe.md/docs/agentic/).

<details>
<summary>Ask an agent with terminal access to set up IWE</summary>

```text
Set up IWE for my notes: install it (brew install iwe-org/iwe/iwe,
npm install -g @iwe-org/iwe, or cargo install iwe iwes iwec), run `iwe init`
in my notes directory, then add the `iwec` MCP server with `--workspace`
set to that folder.
Docs: https://iwe.md/docs/agentic/
```

</details>

### Notes in an online workspace

If you keep notes on iwe.md, each online workspace has its own MCP server and there's nothing to install. To connect Claude Code, replace `your-workspace` with the part before `.iwe.md` in your address:

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

Then run `/mcp` in Claude Code, choose `my-notes` and sign in. You decide whether Claude may only read your notes or edit them too, and you can disconnect it from your account page. More in the [online connection guide](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp).

## iWe apps: browser and Mac

iWe is a block editor built on the same Rust engine as the CLI. Use Modern or Vim shortcuts and press ⌘K to jump to a note or link to it. Renaming a note updates its links. Charts and Mermaid diagrams render in the page. Both apps are free and work offline.

**In the browser: [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · no install · sign-in optional

Start with an empty workspace, a template, or a folder of Markdown files. Notes stay in your browser unless you sign in for online workspaces, sync, and publishing at `<name>.iwe.pub`. You can export a zip at any time.

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="iWe in Safari with a chart of features by stage above a list of linked notes" width="820"></a>

**On the Mac: [download the DMG](https://iwe.md/app/?ref=readme-download)** · macOS 15 or later · works on your own folder, offline · supports local models · optional sync account

The native SwiftUI app edits files in place, so your other tools can keep using the same folder. Watch Claude Code or Codex edit the open document and undo an entire agent run in one step.

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="iWe for Mac with a feature note open and its properties shown above the title" width="820"></a>

### Write with an agent

Ask for a summary, a plan or a chart, and the agent writes it into your note. You can keep typing in the same note while it works. If you both change the same words on the Mac, yours stay and the agent's are kept for you to review.

- **The built-in iWe agent** needs a free account and no API key. It's currently free up to a monthly limit. In the browser, it works in online workspaces.
- **Your own key or a local model:** on the Mac, connect Anthropic, OpenAI or OpenRouter, or run a model with Ollama or LM Studio.
- **Claude Code, Codex or Antigravity:** on the Mac, use the agent you already have, with its existing login.

### Sync your devices

Sync is optional and free. Link a Mac folder to an online workspace and changes go both ways. Open the same note on your Mac and in a browser, and what you type in one appears in the other as you type, as long as Auto-save is on in the Mac app.

A free account includes three online workspaces of 100 MB each. Images and other attachments don't sync yet, and sync isn't end-to-end encrypted. [How sync works](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync).

**[More screenshots and videos on iwe.md →](https://iwe.md/app/?ref=readme-video#videos)**

## Workspace templates

A template is the starting content of a whole workspace: documents, schemas, the workspace config, and the instructions and skills your agent runs with. Each one is an ordinary repository of Markdown you can read before you use it.

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — a knowledge base for a software project, kept by your coding agent: product, specs, plans, bugs, releases and learnings as a graph.
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — campaign memory for a marketing agent: 67 launch venues, a CRM, posts, replies and leads.
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — Marcus Aurelius, Machiavelli and Nietzsche as one graph: 843 passages and 331 concepts, 42 of them traced through all three books.

To use one, clone its repository and work in that folder with the CLI or your editor, or start it in iWe: **New workspace…** in the [browser](https://app.iwe.md/?ref=readme-templates), File ▸ New Workspace from Template… on the Mac. More templates, and how to submit your own, are in the [template registry](https://github.com/iwe-org/templates).

## CLI

| Command | What it does |
|---|---|
| `find` | Search with fuzzy and full-text ranking, plus filters over frontmatter and graph edges |
| `retrieve` | Get a document with its linked context in one call |
| `tree` | Show the hierarchy from any starting point |
| `update` | Guarded edits: frontmatter changes and targeted block operations |
| `schema` | Infer the store's schemas, or validate documents against them |

Retrieve a decision and see which note includes it.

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

The full set — `new`, `extract`, `inline`, `rename`, `delete`, `squash`, `stats`, `normalize`, `export` and more — is in the [CLI reference](https://iwe.md/docs/cli/), with [workflow examples](docs/cli-workflows.md) in this repository.

## Editor integration

IWE's Markdown language server supports navigation, backlinks, completion, formatting, and renaming notes with automatic link updates.

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## Get involved

Projects already build on IWE, as an agent-memory backend and as the graph layer of other tools: see the [running list](https://github.com/iwe-org/iwe/discussions/362), and add yours so we know what not to break. The CLI and the MCP server are the supported ways to integrate today.

Questions, rough edges and examples of how you use it are welcome in [Discussions](https://github.com/iwe-org/iwe/discussions). You can also report a [bug](https://github.com/iwe-org/iwe/issues) or help improve the [documentation](docs/).

If IWE is useful to you, a star helps other people find it.

**Community:** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## License

The engine, CLI, language server and MCP server in this repository are open source under the [Apache License 2.0](LICENSE-APACHE). The iWe apps for Mac and the browser are free to use but not open source.
