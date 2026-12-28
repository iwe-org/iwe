# IWE, un grafo de conocimiento en Markdown para ti y tus agentes de IA

<sub>[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · **Español** · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · [Русский](README.ru.md)</sub>

IWE convierte una carpeta de archivos Markdown en un grafo de conocimiento que puedes consultar y mantener junto con tus agentes de IA. Tus notas siguen siendo archivos Markdown normales que puedes guardar en Git y editar con cualquier herramienta.

Usa las herramientas de código abierto, la aplicación gratuita iWe o ambas con las mismas notas:

- **El motor IWE** está en este repositorio: una CLI, un servidor MCP y un servidor de lenguaje, escritos en Rust. Se ejecutan en tu equipo sin necesidad de una base de datos.
- **[La aplicación iWe](#aplicaciones-iwe-para-navegador-y-mac)** es un editor para Mac y el navegador con un agente integrado. Funciona sin conexión, admite modelos locales y puede sincronizar tus dispositivos con una cuenta gratuita opcional.

En ambos casos, tu agente puede consultar decisiones anteriores, seguir enlaces a notas relacionadas y actualizar el plan de un proyecto.

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[Abrir iWe en el navegador](https://app.iwe.md/?ref=readme-quickstart) · [Descargar para Mac](https://iwe.md/app/?ref=readme-download) · [Conectar un agente de IA](#agentes-de-ia) · [Instalar la CLI](#inicio-rápido)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="iWe para Mac con planes de proyectos y documentos enlazados" width="820"></a>

Encuentra todos los borradores de un proyecto, incluso los que están varios niveles por debajo.

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` sigue los enlaces de inclusión sin límite de profundidad. El filtro selecciona las notas con `status: draft` en los metadatos iniciales (frontmatter).

## Inicio rápido

**Usa la CLI** para trabajar en una carpeta local de archivos Markdown.

```bash
brew install iwe-org/iwe/iwe
```

También puedes instalar IWE con npm (`npm install -g @iwe-org/iwe`) o Cargo (`cargo install iwe iwes iwec`). Consulta la [guía de instalación](https://iwe.md/docs/getting-started/installation/).

Ejecuta estos comandos en tu carpeta de notas.

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` crea `.iwe/config.toml`. `iwe find --limit 10` muestra hasta diez notas. `iwe tree` muestra su jerarquía. Si no hay enlaces de inclusión, todas las notas aparecen al mismo nivel.

## Cómo funciona

La jerarquía se construye con enlaces normales de Markdown. Este es el archivo `project.md` del ejemplo anterior.

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

Un enlace que ocupa un párrafo entero es un [enlace de inclusión](https://iwe.md/docs/concepts/inclusion-links/). Plan y Decisions son notas hijas de Project. El enlace a Research dentro de una frase es una referencia cruzada, así que Research no aparece en el árbol del proyecto. Una nota puede tener varias notas padre sin duplicar el archivo.

[![Grafo de la documentación de IWE](docs/docs-index.svg)](docs/feature-visualization.md)

*Grafo de la documentación de IWE exportado con `iwe export` y organizado con Graphviz. [Dibuja tu propio grafo](docs/feature-visualization.md).*

En nuestra [prueba de rendimiento](docs/benchmark.md), IWE construyó un grafo de 20 000 notas en menos de un segundo en un portátil.

[Compara IWE con Marksman, Markdown Oxide, Obsidian y zk](https://iwe.md/docs/compare/).

## Agentes de IA

Guarda las decisiones, especificaciones y planes en Markdown para que tu agente pueda retomar el trabajo donde lo dejó. Prueba a pedirle lo siguiente.

- ¿Qué decidimos sobre el almacenamiento y por qué?
- Actualiza el plan del proyecto con las decisiones de hoy.
- Mueve los requisitos de autenticación a una nota aparte y asegúrate de que todos los enlaces sigan funcionando.

Cuando cambias el nombre de una nota con IWE, se actualizan todos los enlaces que apuntan a ella. Al editar con `iwe update`, tu agente puede validar el resultado con un [esquema de documento](https://iwe.md/docs/concepts/document-schema/) e indicar cuántos documentos o bloques espera modificar. Si las cifras no coinciden, IWE se detiene antes de guardar los cambios.

### Notas en una carpeta local

Puedes usar las mismas notas con Claude Code, Claude Desktop, Codex, Gemini, Cursor y cualquier herramienta compatible con el [Model Context Protocol](https://modelcontextprotocol.io).

**Claude Code** — Instala el complemento y ejecuta `/iwe:init` en cada proyecto que quieras que el agente recuerde.

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**Configuración de MCP** — Sustituye `/absolute/path/to/notes` por la ruta absoluta de tu carpeta de notas.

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

Para descargar el servidor cuando lo necesites con `npx`, usa `"command": "npx"` y añade `"-y", "@iwe-org/mcp"` al principio de `"args"`. Consulta la [guía de conexión de agentes](https://iwe.md/docs/agentic/).

<details>
<summary>Pide a un agente con acceso a la terminal que configure IWE</summary>

```text
Configura IWE para mis notas. Instálalo con brew install iwe-org/iwe/iwe,
npm install -g @iwe-org/iwe o cargo install iwe iwes iwec. Ejecuta `iwe init`
en mi carpeta de notas y añade el servidor MCP `iwec` con `--workspace`
apuntando a esa carpeta.
Documentación: https://iwe.md/docs/agentic/
```

</details>

### Notas en un espacio de trabajo en línea

Si guardas tus notas en iwe.md, cada espacio de trabajo en línea tiene su propio servidor MCP y no hay que instalar nada. Para conectar Claude Code, sustituye `your-workspace` por la parte de tu dirección que va antes de `.iwe.md`:

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

Después ejecuta `/mcp` en Claude Code, elige `my-notes` e inicia sesión. Tú decides si Claude solo puede leer tus notas o también editarlas, y puedes desconectarlo desde la página de tu cuenta. Más información en la [guía de conexión en línea](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp).

## Aplicaciones iWe para navegador y Mac

iWe es un editor de bloques que usa el mismo motor en Rust que la CLI. Usa los atajos de Modern o Vim y pulsa ⌘K para ir a una nota o enlazarla. Al cambiar el nombre de una nota se actualizan sus enlaces. Los gráficos y diagramas de Mermaid se muestran en la página. Ambas aplicaciones son gratuitas y funcionan sin conexión.

**En el navegador · [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · sin instalación · inicio de sesión opcional

Empieza con un espacio de trabajo vacío, una plantilla o una carpeta de archivos Markdown. Las notas se guardan en el navegador. Si inicias sesión, puedes guardarlas en la nube, sincronizarlas y publicarlas en `<name>.iwe.pub`. Puedes exportarlas en un archivo ZIP cuando quieras.

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="iWe en Safari con un gráfico de funciones por etapa sobre una lista de notas enlazadas" width="820"></a>

**En Mac · [Descargar el DMG](https://iwe.md/app/?ref=readme-download)** · macOS 15 o posterior · trabaja sin conexión en tu propia carpeta · admite modelos locales · cuenta opcional para sincronizar

La aplicación nativa en SwiftUI edita los archivos directamente, así que tus otras herramientas pueden seguir usando la misma carpeta. Puedes ver cómo Claude Code o Codex edita el documento abierto y deshacer todos los cambios de una ejecución del agente en un solo paso.

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="iWe para Mac con la nota de una función abierta y sus propiedades encima del título" width="820"></a>

### Escribe con un agente

Pide un resumen, un plan o un gráfico y el agente lo escribe en tu nota. Puedes seguir escribiendo en la misma nota mientras trabaja. Si en el Mac ambos cambiáis las mismas palabras, se quedan las tuyas y las del agente se guardan para que las revises.

- **El agente iWe integrado** necesita una cuenta gratuita, pero no una clave de API. Por ahora es gratuito hasta un límite mensual. En el navegador funciona en los espacios de trabajo en línea.
- **Tu propia clave o un modelo local:** en el Mac, conecta Anthropic, OpenAI u OpenRouter, o ejecuta un modelo con Ollama o LM Studio.
- **Claude Code, Codex o Antigravity:** en el Mac, usa el agente que ya tienes con su sesión actual.

### Sincroniza tus dispositivos

La sincronización es opcional y gratuita. Vincula una carpeta del Mac a un espacio de trabajo en línea y los cambios se sincronizan en ambos sentidos. Abre la misma nota en el Mac y en un navegador, y lo que escribas en uno aparecerá en el otro al momento, siempre que el guardado automático esté activado en la aplicación para Mac.

Una cuenta gratuita incluye tres espacios de trabajo en línea de 100 MB cada uno. Las imágenes y otros archivos adjuntos aún no se sincronizan, y la sincronización no está cifrada de extremo a extremo. [Cómo funciona la sincronización](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync).

**[Más capturas y vídeos en iwe.md →](https://iwe.md/app/?ref=readme-video#videos)**

## Plantillas de espacios de trabajo

Cada plantilla incluye los documentos, esquemas y ajustes iniciales del espacio de trabajo, junto con las instrucciones y habilidades que usa tu agente. Es un repositorio de Markdown que puedes revisar antes de usarlo.

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — Una base de conocimiento para un proyecto de software que mantiene tu agente de programación. Reúne producto, especificaciones, planes, errores, versiones y lecciones aprendidas en un grafo.
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — Un registro de campañas para un agente de marketing con 67 canales de lanzamiento, un CRM, publicaciones, respuestas y contactos potenciales.
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — Marco Aurelio, Maquiavelo y Nietzsche en un grafo de 843 pasajes y 331 conceptos. Puedes seguir 42 de ellos a través de los tres libros.

Clona el repositorio de una plantilla y trabaja en esa carpeta con la CLI o tu editor. También puedes usarla en iWe. Elige **New workspace…** en el [navegador](https://app.iwe.md/?ref=readme-templates) o File ▸ New Workspace from Template… en Mac. En el [registro de plantillas](https://github.com/iwe-org/templates) encontrarás más opciones e instrucciones para enviar la tuya.

## CLI

| Comando | Función |
|---|---|
| `find` | Busca con coincidencia aproximada y de texto completo, ordena por relevancia y filtra por frontmatter y relaciones del grafo |
| `retrieve` | Recupera un documento y su contexto enlazado en una sola llamada |
| `tree` | Muestra la jerarquía desde cualquier punto |
| `update` | Modifica el frontmatter y bloques concretos con comprobaciones antes de guardar |
| `schema` | Deduce los esquemas de la colección o valida los documentos con ellos |

Recupera una decisión y comprueba qué nota la incluye.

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

La [referencia de la CLI](https://iwe.md/docs/cli/) recoge todos los comandos, entre ellos `new`, `extract`, `inline`, `rename`, `delete`, `squash`, `stats`, `normalize` y `export`. Este repositorio incluye [ejemplos de flujos de trabajo](docs/cli-workflows.md).

## Integración con editores

El servidor de lenguaje Markdown de IWE ofrece navegación, enlaces entrantes, autocompletado y formato. Al cambiar el nombre de una nota, actualiza los enlaces automáticamente.

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## Participa

Varios proyectos usan IWE para almacenar la memoria de agentes o gestionar los grafos de otras herramientas. Consulta la [lista de proyectos](https://github.com/iwe-org/iwe/discussions/362) y añade el tuyo para que sepamos qué no debemos romper. Actualmente admitimos integraciones mediante la CLI y el servidor MCP.

En [Discussions](https://github.com/iwe-org/iwe/discussions) puedes hacer preguntas, comentar dificultades y compartir cómo usas IWE. También puedes informar de un [error](https://github.com/iwe-org/iwe/issues) o ayudar a mejorar la [documentación](docs/).

Si IWE te resulta útil, dale una estrella para que más personas lo descubran.

**Comunidad:** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## Licencia

El motor, la CLI, el servidor de lenguaje y el servidor MCP de este repositorio son de código abierto bajo la [Apache License 2.0](LICENSE-APACHE). Las aplicaciones iWe para Mac y el navegador son gratuitas, pero no son de código abierto.
