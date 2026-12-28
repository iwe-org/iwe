# IWE: 당신과 AI 에이전트를 위한 Markdown 지식 그래프

<sub>[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **한국어** · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · [Русский](README.ru.md)</sub>

IWE는 Markdown 파일이 담긴 폴더를 당신과 AI 에이전트가 함께 검색하고 관리할 수 있는 지식 그래프로 바꿉니다. 노트는 일반 Markdown 파일 그대로이므로 Git으로 관리하고 어떤 도구로든 편집할 수 있습니다.

오픈 소스 도구와 무료 iWe 앱 중 하나만 쓰거나, 같은 노트에서 둘 다 사용할 수 있습니다.

- **IWE 엔진**은 이 저장소에 있습니다. Rust로 작성된 CLI, MCP 서버, 언어 서버이며 데이터베이스 없이 로컬에서 실행됩니다.
- **[iWe 앱](#브라우저와-mac용-iwe-앱)** 은 에이전트가 내장된 Mac 및 브라우저용 편집기입니다. 오프라인에서 작동하고 로컬 모델을 지원하며, 선택 사항인 무료 계정으로 기기를 동기화할 수 있습니다.

어느 쪽을 쓰든 에이전트는 이전 결정 사항을 찾고, 링크를 따라 관련 노트를 읽고, 프로젝트 계획을 업데이트할 수 있습니다.

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[브라우저에서 iWe 열기](https://app.iwe.md/?ref=readme-quickstart) · [Mac용 다운로드](https://iwe.md/app/?ref=readme-download) · [AI 에이전트 연결](#ai-에이전트) · [CLI 설치](#빠른-시작)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="프로젝트 계획과 연결된 문서를 보여주는 Mac용 iWe" width="820"></a>

프로젝트의 모든 하위 단계에서 초안을 찾아보세요.

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0`은 깊이 제한 없이 포함 링크를 따라갑니다. 필터는 frontmatter에 `status: draft`가 있는 노트만 선택합니다.

## 빠른 시작

**CLI 사용** 시 로컬 Markdown 폴더에서 작업할 수 있습니다.

```bash
brew install iwe-org/iwe/iwe
```

npm(`npm install -g @iwe-org/iwe`)과 Cargo(`cargo install iwe iwes iwec`)로도 설치할 수 있습니다. [설치 가이드](https://iwe.md/docs/getting-started/installation/)를 참고하세요.

노트 폴더에서 다음 명령을 실행하세요.

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init`은 `.iwe/config.toml`을 만듭니다. `iwe find --limit 10`은 노트를 최대 10개까지 표시하고 `iwe tree`는 노트의 계층 구조를 보여 줍니다. 포함 링크가 없으면 모든 노트가 같은 단계에 표시됩니다.

## 작동 방식

일반 Markdown 링크로 계층 구조를 만듭니다. 위 예제의 `project.md`를 살펴보세요.

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

한 문단에 링크만 있으면 [포함 링크](https://iwe.md/docs/concepts/inclusion-links/)가 됩니다. Plan과 Decisions는 Project의 하위 노트입니다. 본문 속 Research 링크는 상호 참조이므로 Research는 프로젝트 트리에 나타나지 않습니다. 파일을 복제하지 않고도 한 노트에 여러 상위 노트를 둘 수 있습니다.

[![그래프로 그린 IWE 자체 문서](docs/docs-index.svg)](docs/feature-visualization.md)

*`iwe export`로 내보내고 Graphviz로 배치한 IWE 문서 그래프입니다. [내 노트로 그리기](docs/feature-visualization.md).*

[벤치마크](docs/benchmark.md)에서 IWE는 노트북으로 노트 20,000개의 그래프를 1초 안에 만들었습니다.

[IWE를 Marksman, Markdown Oxide, Obsidian, zk와 비교해 보기](https://iwe.md/docs/compare/).

## AI 에이전트

결정 사항, 명세, 계획을 Markdown에 기록하면 에이전트가 이전 작업을 이어갈 수 있습니다. 이렇게 요청해 보세요.

- 스토리지에 대해 무엇을 결정했고 그 이유는 뭐야?
- 오늘 내린 결정을 프로젝트 계획에 반영해 줘.
- 인증 요구 사항을 별도 노트로 옮기고 모든 링크를 유지해 줘.

IWE로 노트 이름을 바꾸면 해당 노트로 연결되는 모든 링크가 업데이트됩니다. `iwe update`로 편집할 때 에이전트는 [문서 스키마](https://iwe.md/docs/concepts/document-schema/)에 따라 결과를 검증하고 변경할 문서나 블록 수를 지정할 수 있습니다. 개수가 다르면 IWE는 쓰기 전에 작업을 중단합니다.

### 로컬 폴더의 노트

같은 노트를 Claude Code, Claude Desktop, Codex, Gemini, Cursor, 그리고 [Model Context Protocol](https://modelcontextprotocol.io)을 지원하는 모든 도구에서 사용할 수 있습니다.

**Claude Code** — 플러그인을 설치한 뒤, 기억하게 하고 싶은 프로젝트에서 `/iwe:init`을 실행하세요:

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**MCP 설정** — `/absolute/path/to/notes`를 노트 폴더의 절대 경로로 바꾸세요.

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

`npx`로 필요할 때 서버를 가져오려면 `"command": "npx"`를 사용하고 `"args"` 맨 앞에 `"-y", "@iwe-org/mcp"`를 추가하세요. 자세한 내용은 [에이전트 연결 가이드](https://iwe.md/docs/agentic/)에 있습니다.

<details>
<summary>터미널을 사용할 수 있는 에이전트에게 IWE 설정 요청하기</summary>

```text
내 노트를 위해 IWE를 설정해 줘: 설치하고(brew install iwe-org/iwe/iwe,
npm install -g @iwe-org/iwe, 또는 cargo install iwe iwes iwec), 내 노트
디렉터리에서 `iwe init`을 실행한 다음, `--workspace`를 그 폴더로 지정해
`iwec` MCP 서버를 추가해 줘.
문서: https://iwe.md/docs/agentic/
```

</details>

### 온라인 워크스페이스의 노트

노트를 iwe.md에 보관한다면 온라인 워크스페이스마다 자체 MCP 서버가 있으므로 설치할 것이 없습니다. Claude Code를 연결하려면 `your-workspace`를 주소에서 `.iwe.md` 앞부분으로 바꾸세요.

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

그런 다음 Claude Code에서 `/mcp`를 실행하고 `my-notes`를 선택해 로그인하세요. Claude가 노트를 읽기만 할지 편집도 할 수 있을지 직접 정하며, 계정 페이지에서 연결을 해제할 수 있습니다. 자세한 내용은 [온라인 연결 가이드](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp)를 참고하세요.

## 브라우저와 Mac용 iWe 앱

iWe는 CLI와 같은 Rust 엔진 위에 만들어진 블록 편집기입니다. Modern 또는 Vim 단축키를 사용하고, ⌘K를 눌러 노트로 이동하거나 노트를 링크하세요. 노트 이름을 바꾸면 해당 노트의 링크가 업데이트됩니다. 차트와 Mermaid 다이어그램은 페이지 안에서 렌더링됩니다. 두 앱 모두 무료이며 오프라인에서 작동합니다.

**브라우저에서: [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · 설치 불필요 · 로그인 선택 사항

빈 워크스페이스, 템플릿, 또는 Markdown 파일 폴더로 시작하세요. 노트는 브라우저에 보관되며, 로그인하면 클라우드 저장, 동기화, `<name>.iwe.pub` 게시를 사용할 수 있습니다. 언제든 zip으로 내보낼 수 있습니다.

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="Safari에서 연 iWe. 단계별 기능 차트와 그 아래에 연결된 노트 목록이 있는 화면" width="820"></a>

**Mac에서: [DMG 다운로드](https://iwe.md/app/?ref=readme-download)** · macOS 15 이상 · 내 폴더를 오프라인으로 편집 · 로컬 모델 지원 · 동기화 계정은 선택 사항

네이티브 SwiftUI 앱이 파일을 그 자리에서 편집하므로 다른 도구들도 같은 폴더를 계속 사용할 수 있습니다. Claude Code나 Codex가 열려 있는 문서를 편집하는 모습을 지켜볼 수 있습니다. 에이전트가 한 번의 실행에서 변경한 내용을 한꺼번에 되돌릴 수 있습니다.

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="기능 노트를 연 Mac용 iWe. 제목 위에 속성이 표시된 화면" width="820"></a>

### 에이전트와 함께 쓰기

요약, 계획, 차트를 요청하면 에이전트가 노트에 직접 작성합니다. 에이전트가 작업하는 동안에도 같은 노트에 계속 입력할 수 있습니다. Mac에서 같은 단어를 함께 수정하면 내 수정이 남고, 에이전트의 수정은 나중에 검토할 수 있도록 보관됩니다.

- **내장 iWe 에이전트**에는 무료 계정이 필요하지만 API 키는 필요 없습니다. 현재 월 한도까지 무료입니다. 브라우저에서는 온라인 워크스페이스에서 작동합니다.
- **내 키 또는 로컬 모델:** Mac에서 Anthropic, OpenAI, OpenRouter를 연결하거나 Ollama 또는 LM Studio로 모델을 실행하세요.
- **Claude Code, Codex, Antigravity:** Mac에서 이미 사용 중인 에이전트를 기존 로그인 그대로 사용하세요.

### 기기 동기화

동기화는 선택 사항이며 무료입니다. Mac 폴더를 온라인 워크스페이스에 연결하면 변경 사항이 양방향으로 반영됩니다. 같은 노트를 Mac과 브라우저에서 열면 한쪽에 입력한 내용이 바로 다른 쪽에 나타납니다. Mac 앱에서 자동 저장이 켜져 있어야 합니다.

무료 계정에는 각각 100MB인 온라인 워크스페이스 3개가 포함됩니다. 이미지와 기타 첨부 파일은 아직 동기화되지 않으며, 동기화는 종단 간 암호화되지 않습니다. [동기화 작동 방식](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync).

**[더 많은 스크린샷과 영상은 iwe.md에서 →](https://iwe.md/app/?ref=readme-video#videos)**

## 워크스페이스 템플릿

템플릿은 워크스페이스 전체의 시작 콘텐츠입니다. 문서, 스키마, 워크스페이스 설정, 그리고 에이전트가 실행할 때 쓰는 지침과 스킬이 들어 있습니다. 각 템플릿은 평범한 Markdown 저장소이므로 사용하기 전에 읽어 볼 수 있습니다.

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — 코딩 에이전트가 관리하는 소프트웨어 프로젝트 지식 베이스: 제품, 스펙, 계획, 버그, 릴리스, 배운 점을 하나의 그래프로 담습니다.
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — 마케팅 에이전트를 위한 캠페인 메모리: 67개의 출시 채널, CRM, 게시물, 답글, 리드.
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — 마르쿠스 아우렐리우스, 마키아벨리, 니체를 하나의 그래프로: 843개의 구절과 331개의 개념, 그중 42개는 세 권 모두에 걸쳐 추적됩니다.

사용하려면 템플릿 저장소를 클론해 CLI나 편집기로 그 폴더에서 작업하거나, iWe에서 시작하세요. [브라우저](https://app.iwe.md/?ref=readme-templates)에서는 **New workspace…**, Mac에서는 File ▸ New Workspace from Template…을 선택하면 됩니다. 더 많은 템플릿과 직접 제출하는 방법은 [템플릿 레지스트리](https://github.com/iwe-org/templates)에 있습니다.

## CLI

| 명령 | 하는 일 |
|---|---|
| `find` | 유사 검색과 전체 텍스트 검색으로 관련도순 결과를 찾고 frontmatter와 그래프 관계로 필터링 |
| `retrieve` | 한 번의 호출로 문서와 연결된 맥락을 가져오기 |
| `tree` | 임의의 시작점에서 계층 구조 보기 |
| `update` | frontmatter와 지정한 블록을 수정하고 저장 전에 검증 |
| `schema` | 문서 모음의 스키마를 추론하거나, 그에 따라 문서를 검증 |

결정 사항을 가져와 어느 노트에 포함되어 있는지 확인하세요.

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

`new`, `extract`, `inline`, `rename`, `delete`, `squash`, `stats`, `normalize`, `export` 등 전체 명령은 [CLI 레퍼런스](https://iwe.md/docs/cli/)에 있고, 이 저장소에는 [워크플로 예제](docs/cli-workflows.md)도 있습니다.

## 편집기 연동

IWE의 Markdown 언어 서버는 탐색, 백링크, 자동 완성, 서식 지정을 지원하며 노트 이름을 바꾸면 링크를 자동으로 업데이트합니다.

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## 참여하기

이미 여러 프로젝트가 IWE를 에이전트 메모리 백엔드나 다른 도구의 그래프 계층으로 사용하고 있습니다. [계속 갱신되는 목록](https://github.com/iwe-org/iwe/discussions/362)을 보고, 사용 중인 프로젝트도 추가해 주세요. 무엇을 깨뜨리면 안 되는지 저희가 알 수 있습니다. 현재 지원되는 통합 방식은 CLI와 MCP 서버입니다.

질문, 아쉬운 점, 사용 사례 모두 [Discussions](https://github.com/iwe-org/iwe/discussions)에서 환영합니다. [버그](https://github.com/iwe-org/iwe/issues)를 제보하거나 [문서](docs/) 개선을 도와주실 수도 있습니다.

IWE가 유용하다면 star를 눌러 주세요. 다른 사람들이 찾는 데 도움이 됩니다.

**커뮤니티:** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## 라이선스

이 저장소의 엔진, CLI, 언어 서버, MCP 서버는 [Apache License 2.0](LICENSE-APACHE)에 따라 공개된 오픈 소스입니다. Mac 및 브라우저용 iWe 앱은 무료로 사용할 수 있지만 오픈 소스는 아닙니다.
