# IWE, um grafo de conhecimento em Markdown para você e seus agentes de IA

O IWE transforma uma pasta de arquivos Markdown em um grafo de conhecimento que você e seus agentes de IA podem consultar e manter juntos. Suas notas continuam sendo arquivos Markdown comuns que você pode versionar com Git e editar com qualquer ferramenta.

Escreva no app iWe para Mac ou no navegador. Seu agente pode usar a CLI ou o servidor MCP para consultar decisões anteriores, seguir links para notas relacionadas e atualizar o plano de um projeto. O IWE é escrito em Rust e roda localmente sem banco de dados.

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![Downloads](https://img.shields.io/crates/d/iwe.svg)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

[Início rápido](#início-rápido) · [Como funciona](#como-funciona) · [Agentes de IA](#agentes-de-ia) · [Apps](#apps-do-iwe-para-navegador-e-mac) · [Modelos](#modelos-de-espaço-de-trabalho) · [CLI](#cli) · [Comparação](docs/comparison.md) · [iwe.md](https://iwe.md/?ref=readme-header)

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Português (Brasil)** · [Français](README.fr.md) · [Русский](README.ru.md)

**[Abrir o iWe no navegador](https://app.iwe.md/?ref=readme-quickstart) · [Baixar para Mac](https://iwe.md/app/?ref=readme-download) · [Conectar um agente de IA](#agentes-de-ia) · [Instalar a CLI](#início-rápido)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png" alt="iWe para Mac mostrando planos de projetos e documentos interligados" width="820"></a>

Encontre todos os rascunhos de um projeto, mesmo os que estão vários níveis abaixo.

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` segue os links de inclusão sem limite de profundidade. O filtro seleciona notas com `status: draft` no frontmatter.

## Início rápido

**Use a CLI** para trabalhar em uma pasta local de arquivos Markdown.

```bash
brew install iwe-org/iwe/iwe
```

Você também pode instalar o IWE pelo npm (`npm install -g @iwe-org/iwe`) ou pelo Cargo (`cargo install iwe iwes iwec`). Consulte o [guia de instalação](https://iwe.md/docs/getting-started/installation/).

Execute estes comandos na pasta das suas notas.

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` cria o arquivo `.iwe/config.toml`. `iwe find --limit 10` lista até dez notas. `iwe tree` mostra a hierarquia delas. Sem links de inclusão, todas as notas aparecem no mesmo nível.

## Como funciona

A hierarquia é formada por links comuns de Markdown. Veja o arquivo `project.md` do exemplo acima.

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

Um link que ocupa um parágrafo inteiro é um [link de inclusão](https://iwe.md/docs/concepts/inclusion-links/). Plan e Decisions são notas filhas de Project. O link para Research no meio da frase é uma referência cruzada, por isso Research fica fora da árvore do projeto. Uma nota pode ter várias notas pai sem precisar duplicar o arquivo.

[![Grafo da documentação do IWE](docs/docs-index.svg)](docs/feature-visualization.md)

*Grafo da documentação do IWE, exportado com `iwe export` e organizado pelo Graphviz. [Crie o seu grafo](docs/feature-visualization.md).*

Em nosso [teste de desempenho](docs/benchmark.md), o IWE montou um grafo de 20 mil notas em menos de um segundo em um notebook.

[Compare o IWE com Marksman, Markdown Oxide, Obsidian e zk](docs/comparison.md).

## Agentes de IA

Registre decisões, especificações e planos em Markdown para que seu agente possa retomar o trabalho de onde parou. Experimente fazer estes pedidos.

- O que decidimos sobre armazenamento e por quê?
- Atualize o plano do projeto com as decisões de hoje.
- Mova os requisitos de autenticação para uma nota separada e mantenha todos os links funcionando.

Quando você renomeia uma nota pelo IWE, todos os links para ela são atualizados. Ao editar com `iwe update`, seu agente pode validar o resultado com um [esquema de documento](https://iwe.md/docs/concepts/document-schema/) e indicar quantos documentos ou blocos espera alterar. Se a contagem não bater, o IWE interrompe a operação antes de salvar.

Você pode usar as mesmas notas com Claude Code, Claude Desktop, Codex, Gemini, Cursor e qualquer ferramenta compatível com o [Model Context Protocol](https://modelcontextprotocol.io).

**Claude Code** — Instale o plugin e execute `/iwe:init` em cada projeto que o agente deve guardar na memória.

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**Configuração do MCP** — Substitua `/absolute/path/to/notes` pelo caminho absoluto da pasta das suas notas.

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

Para baixar o servidor sob demanda com `npx`, use `"command": "npx"` e adicione `"-y", "@iwe-org/mcp"` ao início de `"args"`. Saiba mais no [guia de conexão de agentes](https://iwe.md/docs/agentic/).

<details>
<summary>Peça a um agente com acesso ao terminal para configurar o IWE</summary>

```text
Configure o IWE para minhas notas. Instale com brew install iwe-org/iwe/iwe,
npm install -g @iwe-org/iwe ou cargo install iwe iwes iwec. Execute `iwe init`
na minha pasta de notas e adicione o servidor MCP `iwec` com `--workspace`
apontando para essa pasta.
Documentação: https://iwe.md/docs/agentic/
```

</details>

## Apps do iWe para navegador e Mac

O iWe é um editor de blocos que usa o mesmo mecanismo em Rust da CLI. Use os atalhos do modo Modern ou Vim e pressione ⌘K para ir até uma nota ou criar um link para ela. Ao renomear uma nota, os links são atualizados. Os gráficos e diagramas Mermaid aparecem na própria página.

**No navegador · [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · sem instalação · login opcional

Comece com um espaço de trabalho vazio, um modelo ou uma pasta de arquivos Markdown. As notas ficam no navegador. Ao fazer login, você pode armazená-las na nuvem, sincronizá-las e publicá-las em `<name>.iwe.pub`. Exporte tudo em ZIP quando quiser.

**No Mac · [Baixar o DMG](https://iwe.md/app/?ref=readme-download)** · grátis · macOS 15 ou posterior · funciona offline na sua pasta

O app nativo em SwiftUI edita os arquivos diretamente, por isso outras ferramentas podem continuar usando a mesma pasta. Acompanhe as edições do Claude Code ou do Codex no documento aberto e desfaça uma execução inteira do agente de uma só vez.

**Seu agente escrevendo na página** (2 min) — O Claude Code enxuga um parágrafo, escreve uma nova seção e adiciona um gráfico dos bugs em aberto que se atualiza sempre que um deles muda de etapa.

https://github.com/user-attachments/assets/e57763df-46c9-4aea-92a2-ddd0d1010091

**[Mais capturas de tela e vídeos em iwe.md →](https://iwe.md/app/?ref=readme-video#videos)**

## Modelos de espaço de trabalho

Cada modelo traz os documentos, esquemas e configurações iniciais do espaço de trabalho, além das instruções e habilidades que o agente usa. É um repositório de Markdown que você pode examinar antes de usar.

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — Uma base de conhecimento de um projeto de software mantida pelo seu agente de programação. Reúne produto, especificações, planos, bugs, versões e aprendizados em um grafo.
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — Histórico de campanhas para um agente de marketing, com 67 canais de lançamento, um CRM, publicações, respostas e leads.
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — Marco Aurélio, Maquiavel e Nietzsche em um grafo de 843 trechos e 331 conceitos. Você pode acompanhar 42 desses conceitos nos três livros.

Clone o repositório do modelo e trabalhe na pasta com a CLI ou seu editor. Para começar no iWe, selecione **New workspace…** no [navegador](https://app.iwe.md/?ref=readme-templates) ou File ▸ New Workspace from Template… no Mac. O [catálogo de modelos](https://github.com/iwe-org/templates) traz mais opções e explica como enviar seu próprio modelo.

## CLI

| Comando | Função |
|---|---|
| `find` | Busca com correspondência aproximada e de texto completo, ordena por relevância e filtra por frontmatter e relações do grafo |
| `retrieve` | Recupera um documento e seu contexto vinculado em uma única chamada |
| `tree` | Mostra a hierarquia a partir de qualquer ponto |
| `update` | Altera o frontmatter e blocos específicos com verificações antes de salvar |
| `schema` | Infere os esquemas do acervo ou valida os documentos com base neles |

Consulte uma decisão e veja qual nota a inclui.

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

A [referência da CLI](https://iwe.md/docs/cli/) lista todos os comandos, incluindo `new`, `extract`, `inline`, `rename`, `delete`, `squash`, `stats`, `normalize` e `export`. Este repositório também traz [exemplos de fluxos de trabalho](docs/cli-workflows.md).

## Integração com editores

O servidor de linguagem Markdown do IWE oferece navegação, links de entrada, preenchimento automático e formatação. Ao renomear uma nota, ele atualiza os links automaticamente.

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## Participe

Vários projetos usam o IWE para armazenar a memória de agentes ou gerenciar os grafos de outras ferramentas. Confira a [lista de projetos](https://github.com/iwe-org/iwe/discussions/362) e inclua o seu para sabermos o que não podemos quebrar. Hoje oferecemos suporte a integrações pela CLI e pelo servidor MCP.

Use o [Discussions](https://github.com/iwe-org/iwe/discussions) para tirar dúvidas, apontar dificuldades e compartilhar como usa o IWE. Você também pode relatar um [bug](https://github.com/iwe-org/iwe/issues) ou ajudar a melhorar a [documentação](docs/).

Se o IWE é útil para você, dê uma estrela para ajudar outras pessoas a conhecê-lo.

**Comunidade:** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## Licença

[Apache License 2.0](LICENSE-APACHE)
