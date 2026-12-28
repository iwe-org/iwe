# IWE: ein Markdown-Wissensgraph für dich und deine KI-Agenten

<sub>[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · **Deutsch** · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · [Русский](README.ru.md)</sub>

IWE macht aus einem Ordner mit Markdown-Dateien einen Wissensgraphen, den du und deine KI-Agenten gemeinsam durchsuchen und pflegen könnt. Deine Notizen bleiben gewöhnliche Markdown-Dateien, die du in Git ablegen und mit jedem Werkzeug bearbeiten kannst.

Nutze die Open-Source-Werkzeuge, die kostenlose iWe-App oder beides mit denselben Notizen:

- **Die IWE-Engine** liegt in diesem Repository: eine CLI, ein MCP-Server und ein Language Server, geschrieben in Rust. Sie laufen lokal ohne Datenbank.
- **[Die iWe-App](#iwe-apps-für-browser-und-mac)** ist ein Editor für den Mac und den Browser mit eingebautem Agenten. Sie funktioniert offline, unterstützt lokale Modelle und kann deine Geräte über ein optionales kostenloses Konto synchronisieren.

In beiden Fällen kann dein Agent frühere Entscheidungen finden, Links zu verwandten Notizen folgen und den Projektplan aktualisieren.

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[iWe im Browser öffnen](https://app.iwe.md/?ref=readme-quickstart) · [Für Mac herunterladen](https://iwe.md/app/?ref=readme-download) · [KI-Agenten verbinden](#ki-agenten) · [CLI installieren](#schnellstart)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="iWe für Mac mit Projektplänen und verknüpften Dokumenten" width="820"></a>

Finde alle Entwürfe eines Projekts, auch über mehrere Ebenen hinweg.

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` folgt Einbindungen bis in jede Tiefe. Der Filter wählt Notizen mit `status: draft` im Frontmatter aus.

## Schnellstart

**Mit der CLI** arbeitest du in einem lokalen Ordner mit Markdown-Dateien.

```bash
brew install iwe-org/iwe/iwe
```

Auch über npm (`npm install -g @iwe-org/iwe`) und Cargo (`cargo install iwe iwes iwec`). Siehe die [Installationsanleitung](https://iwe.md/docs/getting-started/installation/).

Führe diese Befehle im Ordner mit deinen Notizen aus.

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` erstellt `.iwe/config.toml`. `iwe find --limit 10` listet bis zu zehn Notizen auf. `iwe tree` zeigt ihre Hierarchie. Ohne Einbindungen stehen alle Notizen auf derselben Ebene.

## So funktioniert es

Die Hierarchie entsteht aus gewöhnlichen Markdown-Links. So sieht `project.md` aus dem Beispiel oben aus.

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

Ein Link in einem eigenen Absatz ist ein [Einbindungslink](https://iwe.md/docs/concepts/inclusion-links/). Plan und Decisions sind Project untergeordnet. Der Link zu Research im Fließtext ist ein Querverweis, daher erscheint Research nicht im Projektbaum. Eine Notiz kann ohne Kopien mehrere übergeordnete Notizen haben.

[![Die Dokumente der IWE-Dokumentation als Graph](docs/docs-index.svg)](docs/feature-visualization.md)

*Die IWE-Dokumentation als Graph, mit `iwe export` exportiert und mit Graphviz angeordnet. [Erstelle deinen eigenen Graphen](docs/feature-visualization.md).*

In unserem [Benchmark](docs/benchmark.md) hat IWE den Graphen für 20.000 Notizen auf einem Laptop in unter einer Sekunde aufgebaut.

[IWE im Vergleich mit Marksman, Markdown Oxide, Obsidian und zk](https://iwe.md/docs/compare/).

## KI-Agenten

Halte Entscheidungen, Spezifikationen und Pläne in Markdown fest, damit dein Agent später daran anknüpfen kann. Frag ihn zum Beispiel:

- Was haben wir zur Datenspeicherung entschieden, und warum?
- Aktualisiere den Projektplan mit den Entscheidungen von heute.
- Verschiebe die Anforderungen an die Authentifizierung in eine eigene Notiz und halte alle Links intakt.

Benennst du eine Notiz über IWE um, werden alle Links darauf aktualisiert. Bei Änderungen mit `iwe update` kann dein Agent das Ergebnis anhand eines [Dokumentschemas](https://iwe.md/docs/concepts/document-schema/) prüfen und angeben, wie viele Dokumente oder Blöcke er ändern will. Bei Abweichungen bricht IWE vor dem Schreiben ab.

### Notizen in einem lokalen Ordner

Dieselben Notizen funktionieren mit Claude Code, Claude Desktop, Codex, Gemini, Cursor und jedem Werkzeug, das das [Model Context Protocol](https://modelcontextprotocol.io) unterstützt.

**Claude Code** – installiere das Plugin und führe dann `/iwe:init` in jedem Projekt aus, das sich dein Agent merken soll:

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**MCP einrichten** – Ersetze `/absolute/path/to/notes` durch den absoluten Pfad zu deinen Notizen.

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

Um den Server bei Bedarf mit `npx` zu holen, nutze `"command": "npx"` und stelle `"-y", "@iwe-org/mcp"` an den Anfang von `"args"`. Mehr in der [Anleitung zur Agentenanbindung](https://iwe.md/docs/agentic/).

<details>
<summary>IWE von einem Agenten mit Terminalzugriff einrichten lassen</summary>

```text
Richte IWE für meine Notizen ein: Installiere es (brew install iwe-org/iwe/iwe,
npm install -g @iwe-org/iwe oder cargo install iwe iwes iwec), führe `iwe init`
in meinem Notizverzeichnis aus und füge dann den MCP-Server `iwec` hinzu, mit
`--workspace` auf diesen Ordner gesetzt.
Dokumentation: https://iwe.md/docs/agentic/
```

</details>

### Notizen in einem Online-Workspace

Liegen deine Notizen auf iwe.md, hat jeder Online-Workspace einen eigenen MCP-Server, und du musst nichts installieren. Um Claude Code zu verbinden, ersetze `your-workspace` durch den Teil deiner Adresse vor `.iwe.md`:

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

Führe dann in Claude Code `/mcp` aus, wähle `my-notes` und melde dich an. Du entscheidest, ob Claude deine Notizen nur lesen oder auch bearbeiten darf, und kannst die Verbindung auf deiner Kontoseite wieder trennen. Mehr dazu in der [Anleitung zur Online-Verbindung](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp).

## iWe-Apps für Browser und Mac

iWe ist ein Block-Editor, gebaut auf derselben Rust-Engine wie die CLI. Nutze Modern- oder Vim-Tastenkürzel und drücke ⌘K, um zu einer Notiz zu springen oder sie zu verlinken. Beim Umbenennen einer Notiz werden ihre Links aktualisiert. Grafiken und Mermaid-Diagramme erscheinen direkt auf der Seite. Beide Apps sind kostenlos und funktionieren offline.

**Im Browser: [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · keine Installation · Anmeldung optional

Beginne mit einem leeren Workspace, einer Vorlage oder einem Ordner mit Markdown-Dateien. Die Notizen bleiben in deinem Browser, solange du dich nicht für Cloud-Speicher, Synchronisierung und die Veröffentlichung unter `<name>.iwe.pub` anmeldest. Ein ZIP-Export ist jederzeit möglich.

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="iWe in Safari mit einem Diagramm der Features nach Phase über einer Liste verknüpfter Notizen" width="820"></a>

**Auf dem Mac: [DMG herunterladen](https://iwe.md/app/?ref=readme-download)** · macOS 15 oder neuer · arbeitet offline mit deinem eigenen Ordner · unterstützt lokale Modelle · optionales Konto für die Synchronisierung

Die native SwiftUI-App bearbeitet die Dateien direkt im Ordner, sodass deine anderen Werkzeuge denselben Ordner weiter nutzen können. Sieh zu, wie Claude Code oder Codex das geöffnete Dokument bearbeitet, und mach einen ganzen Agentenlauf in einem Schritt rückgängig.

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="iWe für Mac mit einer geöffneten Feature-Notiz, deren Eigenschaften über dem Titel stehen" width="820"></a>

### Mit einem Agenten schreiben

Bitte um eine Zusammenfassung, einen Plan oder ein Diagramm, und der Agent schreibt das Ergebnis in deine Notiz. Du kannst in derselben Notiz weiterschreiben, während er arbeitet. Ändert ihr auf dem Mac dieselben Wörter, bleiben deine stehen, und die des Agenten werden aufbewahrt, damit du sie prüfen kannst.

- **Der eingebaute iWe-Agent** braucht ein kostenloses Konto, aber keinen API-Schlüssel. Er ist derzeit bis zu einem monatlichen Limit kostenlos. Im Browser arbeitet er in Online-Workspaces.
- **Eigener Schlüssel oder lokales Modell:** Verbinde auf dem Mac Anthropic, OpenAI oder OpenRouter, oder nutze ein Modell mit Ollama oder LM Studio.
- **Claude Code, Codex oder Antigravity:** Nutze auf dem Mac den Agenten, den du schon hast, mit deiner bestehenden Anmeldung.

### Geräte synchronisieren

Die Synchronisierung ist optional und kostenlos. Verknüpfe einen Ordner auf dem Mac mit einem Online-Workspace, und Änderungen werden in beide Richtungen übertragen. Öffne dieselbe Notiz auf dem Mac und im Browser: Was du an einer Stelle tippst, erscheint sofort an der anderen, solange in der Mac-App das automatische Sichern eingeschaltet ist.

Ein kostenloses Konto umfasst drei Online-Workspaces mit je 100 MB. Bilder und andere Anhänge werden noch nicht synchronisiert, und die Synchronisierung ist nicht Ende-zu-Ende-verschlüsselt. [So funktioniert die Synchronisierung](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync).

**[Mehr Screenshots und Videos auf iwe.md →](https://iwe.md/app/?ref=readme-video#videos)**

## Workspace-Vorlagen

Eine Vorlage ist der Startinhalt eines ganzen Workspace: Dokumente, Schemas, die Workspace-Konfiguration sowie die Anweisungen und Skills, mit denen dein Agent arbeitet. Jede ist ein gewöhnliches Markdown-Repository, das du lesen kannst, bevor du es verwendest.

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) – eine Wissensbasis für ein Softwareprojekt, gepflegt von deinem Coding-Agenten: Produkt, Spezifikationen, Pläne, Bugs, Releases und Erkenntnisse als Graph.
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) – Kampagnengedächtnis für einen Marketing-Agenten: 67 Launch-Kanäle, ein CRM, Beiträge, Antworten und Leads.
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) – Mark Aurel, Machiavelli und Nietzsche als ein Graph: 843 Passagen und 331 Konzepte, 42 davon durch alle drei Bücher verfolgt.

Um eine zu verwenden, klone ihr Repository und arbeite in diesem Ordner mit der CLI oder deinem Editor, oder starte sie in iWe: **New workspace…** im [Browser](https://app.iwe.md/?ref=readme-templates), File ▸ New Workspace from Template… auf dem Mac. Weitere Vorlagen und wie du deine eigene einreichst, findest du in der [Vorlagen-Registry](https://github.com/iwe-org/templates).

## CLI

| Befehl | Was er tut |
|---|---|
| `find` | Unscharf und im Volltext suchen, Ergebnisse nach Relevanz sortieren und nach Frontmatter und Beziehungen im Graphen filtern |
| `retrieve` | Ein Dokument mit seinem verknüpften Kontext in einem Aufruf holen |
| `tree` | Die Hierarchie von einem beliebigen Startpunkt aus anzeigen |
| `update` | Abgesicherte Änderungen: Frontmatter-Änderungen und gezielte Blockoperationen |
| `schema` | Die Schemas des Bestands ableiten oder Dokumente dagegen validieren |

Rufe eine Entscheidung ab und sieh nach, welche Notiz sie einbindet.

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

Die vollständige Befehlsliste – `new`, `extract`, `inline`, `rename`, `delete`, `squash`, `stats`, `normalize`, `export` und mehr – steht in der [CLI-Referenz](https://iwe.md/docs/cli/), mit [Workflow-Beispielen](docs/cli-workflows.md) in diesem Repository.

## Editorintegration

Der Markdown-Sprachserver von IWE unterstützt Navigation, Rückverweise, Autovervollständigung und Formatierung. Beim Umbenennen einer Notiz aktualisiert er die Links darauf.

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## Mitmachen

Projekte bauen bereits auf IWE auf, als Gedächtnis-Backend für Agenten und als Graphschicht anderer Werkzeuge: Sieh dir die [laufende Liste](https://github.com/iwe-org/iwe/discussions/362) an und trage deines ein, damit wir wissen, was wir nicht kaputt machen dürfen. Die CLI und der MCP-Server sind derzeit die unterstützten Wege zur Integration.

Fragen, Hinweise auf Probleme und Anwendungsbeispiele sind in den [Discussions](https://github.com/iwe-org/iwe/discussions) willkommen. Du kannst auch einen [Bug](https://github.com/iwe-org/iwe/issues) melden oder helfen, die [Dokumentation](docs/) zu verbessern.

Wenn IWE dir nützt, hilft ein Stern anderen, es zu finden.

**Community:** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## Lizenz

Die Engine, die CLI, der Language Server und der MCP-Server in diesem Repository sind Open Source unter der [Apache License 2.0](LICENSE-APACHE). Die iWe-Apps für Mac und Browser sind kostenlos nutzbar, aber nicht Open Source.
