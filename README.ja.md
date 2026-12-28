# IWE：あなたと AI エージェントのための Markdown ナレッジグラフ

<sub>[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · **日本語** · [Deutsch](README.de.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · [Русский](README.ru.md)</sub>

IWE は Markdown ファイルのフォルダを、あなたと AI エージェントが一緒に検索・管理できるナレッジグラフに変えます。ノートは通常の Markdown ファイルのままなので、Git で管理し、好きなツールで編集できます。

オープンソースのツール、無料の iWe アプリ、またはその両方を、同じノートで使えます。

- **IWE エンジン**はこのリポジトリにあります。Rust 製の CLI、MCP サーバー、言語サーバーで、データベースなしでローカルで動作します。
- **[iWe アプリ](#ブラウザと-mac-の-iwe-アプリ)** は、エージェントを内蔵した Mac とブラウザ向けのエディタです。オフラインで動作し、ローカルモデルに対応しています。任意の無料アカウントを使えば、デバイス間で同期できます。

どちらを使っても、エージェントは過去の決定を探し、リンク先のノートをたどり、プロジェクト計画を更新できます。

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[ブラウザで iWe を開く](https://app.iwe.md/?ref=readme-quickstart) · [Mac 版をダウンロード](https://iwe.md/app/?ref=readme-download) · [AI エージェントを接続](#ai-エージェント) · [CLI をインストール](#クイックスタート)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="プロジェクト計画とリンクされたドキュメントを表示する Mac 版 iWe" width="820"></a>

プロジェクトの階層をたどって、すべての下書きを探してみましょう。

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` で包含リンクを深さの制限なくたどります。フィルタで frontmatter に `status: draft` があるノートを絞り込みます。

## クイックスタート

**CLI を使う**と、ローカルの Markdown フォルダで作業できます。

```bash
brew install iwe-org/iwe/iwe
```

npm（`npm install -g @iwe-org/iwe`）と Cargo（`cargo install iwe iwes iwec`）でもインストールできます。[インストールガイド](https://iwe.md/docs/getting-started/installation/)をご覧ください。

ノートのフォルダで次のコマンドを実行します。

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` は `.iwe/config.toml` を作成します。`iwe find --limit 10` は最大 10 件のノートを表示し、`iwe tree` はその階層を表示します。包含リンクがなければ、すべてのノートが同じ階層に並びます。

## 仕組み

通常の Markdown リンクで階層を作れます。先ほどの例の `project.md` を見てみましょう。

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

独立した段落に置いたリンクは[包含リンク](https://iwe.md/docs/concepts/inclusion-links/)です。Plan と Decisions は Project の子になります。文中の Research へのリンクは相互参照なので、Research はこのツリーに表示されません。ファイルを複製せずに、ひとつのノートに複数の親を持たせられます。

[![グラフとして描いた IWE 自身のドキュメント](docs/docs-index.svg)](docs/feature-visualization.md)

*IWE のドキュメントを `iwe export` で書き出し、Graphviz で配置したグラフです。[自分のノートで描く](docs/feature-visualization.md)。*

[ベンチマーク](docs/benchmark.md)では、IWE はノート PC で 20,000 件のノートのグラフを 1 秒未満で構築しました。

[IWE を Marksman、Markdown Oxide、Obsidian、zk と比較する](https://iwe.md/docs/compare/)。

## AI エージェント

決定事項、仕様、計画を Markdown に残すと、エージェントは前回の続きから作業できます。たとえば次のように依頼できます。

- ストレージについて何を決めたの？ その理由も教えて。
- 今日の決定をプロジェクト計画に反映して。
- 認証の要件を別のノートに切り出して、リンクはすべて維持して。

IWE でノート名を変更すると、そのノートへのリンクがすべて更新されます。`iwe update` では、エージェントが編集結果を[ドキュメントスキーマ](https://iwe.md/docs/concepts/document-schema/)に照らして検証し、変更予定のドキュメント数やブロック数を指定できます。数が合わない場合、IWE は書き込み前に処理を中止します。

### ローカルフォルダのノート

同じノートを Claude Code、Claude Desktop、Codex、Gemini、Cursor、そして [Model Context Protocol](https://modelcontextprotocol.io) に対応するあらゆるツールで使えます。

**Claude Code** — プラグインをインストールしてから、記憶させたいプロジェクトで `/iwe:init` を実行します：

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**MCP の設定** — `/absolute/path/to/notes` をノートフォルダの絶対パスに置き換えてください。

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

`npx` で必要に応じてサーバーを取得するには、`"command": "npx"` を使い、`"args"` の先頭に `"-y", "@iwe-org/mcp"` を加えてください。詳しくは[エージェント接続ガイド](https://iwe.md/docs/agentic/)をご覧ください。

<details>
<summary>ターミナルを使えるエージェントに IWE のセットアップを依頼する</summary>

```text
私のノート用に IWE をセットアップして：インストールし（brew install iwe-org/iwe/iwe、
npm install -g @iwe-org/iwe、または cargo install iwe iwes iwec）、ノートの
ディレクトリで `iwe init` を実行してから、`--workspace` にそのフォルダを指定して
`iwec` MCP サーバーを追加して。
ドキュメント：https://iwe.md/docs/agentic/
```

</details>

### オンラインワークスペースのノート

ノートを iwe.md に置いている場合、オンラインワークスペースごとに専用の MCP サーバーがあり、インストールは不要です。Claude Code を接続するには、`your-workspace` をアドレスの `.iwe.md` より前の部分に置き換えます。

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

次に Claude Code で `/mcp` を実行し、`my-notes` を選んでサインインします。Claude にノートの読み取りだけを許可するか、編集も許可するかを選べます。接続はアカウントページで解除できます。詳しくは[オンライン接続ガイド](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp)をご覧ください。

## ブラウザと Mac の iWe アプリ

iWe は、CLI と同じ Rust エンジンの上に作られたブロックエディタです。Modern または Vim のショートカットが使え、⌘K でノートへ移動したりリンクを張ったりできます。ノート名を変更すると、そのノートへのリンクが更新されます。チャートと Mermaid 図はページ内に描画されます。どちらのアプリも無料で、オフラインで動作します。

**ブラウザで：[app.iwe.md](https://app.iwe.md/?ref=readme-web)** · インストール不要 · サインインは任意

空のワークスペース、テンプレート、または Markdown ファイルのフォルダから始められます。ノートはブラウザ内に保存され、サインインするとクラウド保存、同期、`<name>.iwe.pub` での公開が使えます。いつでも zip としてエクスポートできます。

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="Safari で開いた iWe。ステージ別の機能のチャートと、その下に並ぶリンクされたノートの一覧" width="820"></a>

**Mac で：[DMG をダウンロード](https://iwe.md/app/?ref=readme-download)** · macOS 15 以降 · 自分のフォルダをオフラインで編集 · ローカルモデルに対応 · 同期用アカウントは任意

ネイティブの SwiftUI アプリがファイルをその場で編集するので、他のツールも同じフォルダを使い続けられます。Claude Code や Codex が開いているドキュメントを編集する様子を見ながら、エージェントが 1 回の実行で加えた変更をまとめて取り消せます。

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="Mac 版 iWe で開いた機能のノート。タイトルの上にプロパティが表示されている" width="820"></a>

### エージェントと一緒に書く

要約、計画、チャートを頼むと、エージェントがノートに書き込みます。エージェントの作業中も、同じノートに入力を続けられます。Mac で同じ言葉を両者が変更した場合は、あなたの変更が残り、エージェントの変更は後で確認できるように保管されます。

- **内蔵の iWe エージェント**には無料アカウントが必要ですが、API キーは不要です。現在は月間上限まで無料で使えます。ブラウザでは、オンラインワークスペースで動作します。
- **自分のキーまたはローカルモデル**：Mac では、Anthropic、OpenAI、OpenRouter に接続するか、Ollama や LM Studio でモデルを実行できます。
- **Claude Code、Codex、Antigravity**：Mac では、すでにお使いのエージェントを既存のログインのまま使えます。

### デバイスを同期する

同期は任意で、無料です。Mac のフォルダをオンラインワークスペースにリンクすると、変更が双方向に反映されます。同じノートを Mac とブラウザで開くと、一方で入力した内容がすぐにもう一方に表示されます。Mac アプリで自動保存がオンになっている必要があります。

無料アカウントには、それぞれ 100 MB のオンラインワークスペースが 3 つ含まれます。画像などの添付ファイルはまだ同期されません。また、同期はエンドツーエンドで暗号化されていません。[同期の仕組み](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync)。

**[そのほかのスクリーンショットと動画は iwe.md で →](https://iwe.md/app/?ref=readme-video#videos)**

## ワークスペーステンプレート

テンプレートは、ワークスペース全体の出発点となるコンテンツです。ドキュメント、スキーマ、ワークスペース設定、そしてエージェントが使う指示とスキルが含まれます。どれも普通の Markdown リポジトリなので、使う前に読めます。

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — コーディングエージェントが管理するソフトウェアプロジェクトのナレッジベース：プロダクト、仕様、計画、バグ、リリース、学びをひとつのグラフにまとめます。
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — マーケティングエージェントのためのキャンペーンメモリ：67 のローンチ先、CRM、投稿、返信、リード。
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — マルクス・アウレリウス、マキャヴェッリ、ニーチェをひとつのグラフに：843 の節と 331 の概念、そのうち 42 は 3 冊すべてを通してたどれます。

使うには、テンプレートのリポジトリをクローンしてそのフォルダを CLI やエディタで開くか、iWe で始めます。[ブラウザ](https://app.iwe.md/?ref=readme-templates)では **New workspace…**、Mac では File ▸ New Workspace from Template… を選びます。そのほかのテンプレートと、自分のテンプレートを提出する方法は[テンプレートレジストリ](https://github.com/iwe-org/templates)にあります。

## CLI

| コマンド | 内容 |
|---|---|
| `find` | あいまい検索と全文検索のランキング、frontmatter とグラフのエッジに対するフィルタ |
| `retrieve` | 1 回の呼び出しで、ドキュメントとリンクされたコンテキストを取得 |
| `tree` | 任意の起点から階層を表示 |
| `update` | ガード付きの編集：frontmatter の変更とブロック単位の操作 |
| `schema` | ストアのスキーマを推論、またはそれに照らしてドキュメントを検証 |

決定事項を取得し、どのノートに含まれているかを確認できます。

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

すべてのコマンド（`new`、`extract`、`inline`、`rename`、`delete`、`squash`、`stats`、`normalize`、`export` など）は [CLI リファレンス](https://iwe.md/docs/cli/)にあり、このリポジトリには[ワークフローの例](docs/cli-workflows.md)もあります。

## エディタ連携

IWE の Markdown 言語サーバーは、ナビゲーション、バックリンク、補完、整形に対応し、ノート名の変更時にリンクを自動更新します。

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## 参加する

すでに複数のプロジェクトが、エージェントのメモリバックエンドや他のツールのグラフ層として IWE の上に作られています。[プロジェクト一覧](https://github.com/iwe-org/iwe/discussions/362)をご覧のうえ、あなたのプロジェクトも追加してください。壊してはいけないものを私たちが把握できます。現在サポートされている連携方法は CLI と MCP サーバーです。

質問、改善点のご指摘、使い方の例は、すべて [Discussions](https://github.com/iwe-org/iwe/discussions) で歓迎します。[バグ](https://github.com/iwe-org/iwe/issues)の報告や、[ドキュメント](docs/)の改善への協力も歓迎します。

IWE が役に立ったら、star を付けてもらえると、他の人が見つけやすくなります。

**コミュニティ：** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## ライセンス

このリポジトリのエンジン、CLI、言語サーバー、MCP サーバーは、[Apache License 2.0](LICENSE-APACHE) に基づくオープンソースです。Mac とブラウザ向けの iWe アプリは無料で使えますが、オープンソースではありません。
