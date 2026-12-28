# IWE, un graphe de connaissances en Markdown pour vous et vos agents IA

<sub>[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · **Français** · [Русский](README.ru.md)</sub>

IWE transforme un dossier de fichiers Markdown en un graphe de connaissances que vous et vos agents IA pouvez interroger et enrichir ensemble. Vos notes restent de simples fichiers Markdown que vous pouvez gérer avec Git et modifier avec les outils de votre choix.

Utilisez les outils open source, l’application gratuite iWe ou les deux avec les mêmes notes :

- **Le moteur IWE** se trouve dans ce dépôt : une CLI, un serveur MCP et un serveur de langage, écrits en Rust. Ils fonctionnent en local sans base de données.
- **[L’application iWe](#applications-iwe-pour-navigateur-et-mac)** est un éditeur pour Mac et navigateur avec un agent intégré. Elle fonctionne hors ligne, prend en charge les modèles locaux et peut synchroniser vos appareils grâce à un compte gratuit facultatif.

Dans les deux cas, votre agent peut retrouver des décisions passées, suivre les liens vers des notes connexes et mettre à jour le plan d’un projet.

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![GitHub downloads](https://img.shields.io/github/downloads/iwe-org/iwe/total?label=GitHub%20downloads)](https://github.com/iwe-org/iwe/releases)
[![Crates.io downloads](https://img.shields.io/crates/d/iwe.svg?label=crates.io%20downloads)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

**[Ouvrir iWe dans le navigateur](https://app.iwe.md/?ref=readme-quickstart) · [Télécharger pour Mac](https://iwe.md/app/?ref=readme-download) · [Connecter un agent IA](#agents-ia) · [Installer la CLI](#démarrage-rapide)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png?v=1.31.0" alt="iWe pour Mac avec des plans de projet et des documents reliés entre eux" width="820"></a>

Retrouvez tous les brouillons d’un projet, même à plusieurs niveaux de profondeur.

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` suit les liens d’inclusion sans limite de profondeur. Le filtre sélectionne les notes dont les métadonnées en tête de fichier (frontmatter) contiennent `status: draft`.

## Démarrage rapide

**Utilisez la CLI** pour travailler dans un dossier local de fichiers Markdown.

```bash
brew install iwe-org/iwe/iwe
```

Vous pouvez aussi installer IWE avec npm (`npm install -g @iwe-org/iwe`) ou Cargo (`cargo install iwe iwes iwec`). Consultez le [guide d’installation](https://iwe.md/docs/getting-started/installation/).

Exécutez ces commandes dans le dossier de vos notes.

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` crée le fichier `.iwe/config.toml`. `iwe find --limit 10` affiche jusqu’à dix notes. `iwe tree` affiche leur hiérarchie. Sans liens d’inclusion, toutes les notes apparaissent au même niveau.

## Fonctionnement

De simples liens Markdown définissent la hiérarchie. Voici le fichier `project.md` de l’exemple précédent.

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

Un lien qui occupe à lui seul un paragraphe est un [lien d’inclusion](https://iwe.md/docs/concepts/inclusion-links/). Plan et Decisions sont des notes enfants de Project. Le lien vers Research dans la phrase est un renvoi, donc Research ne figure pas dans l’arborescence du projet. Une note peut avoir plusieurs parents sans que le fichier soit dupliqué.

[![La documentation d’IWE sous forme de graphe](docs/docs-index.svg)](docs/feature-visualization.md)

*Graphe de la documentation d’IWE, exporté avec `iwe export` et mis en page par Graphviz. [Créez votre propre graphe](docs/feature-visualization.md).*

Lors de notre [test de performance](docs/benchmark.md), IWE a construit un graphe de 20 000 notes en moins d’une seconde sur un ordinateur portable.

[Comparer IWE à Marksman, Markdown Oxide, Obsidian et zk](https://iwe.md/docs/compare/).

## Agents IA

Consignez vos décisions, spécifications et plans en Markdown pour que votre agent puisse reprendre le travail là où il l’a laissé. Essayez ces demandes.

- Qu’avons-nous décidé pour le stockage et pourquoi ?
- Mets à jour le plan du projet avec les décisions prises aujourd’hui.
- Déplace les exigences d’authentification dans une note distincte en préservant tous les liens.

Quand vous renommez une note avec IWE, tous les liens vers cette note sont mis à jour. Avec `iwe update`, votre agent peut valider le résultat à l’aide d’un [schéma de document](https://iwe.md/docs/concepts/document-schema/) et indiquer le nombre de documents ou de blocs qu’il prévoit de modifier. Si le nombre diffère, IWE s’arrête avant d’écrire les changements.

### Notes dans un dossier local

Les mêmes notes sont accessibles à Claude Code, Claude Desktop, Codex, Gemini, Cursor et à tout outil compatible avec le [Model Context Protocol](https://modelcontextprotocol.io).

**Claude Code** — Installez le plugin, puis exécutez `/iwe:init` dans chaque projet que l’agent doit garder en mémoire.

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**Configuration de MCP** — Remplacez `/absolute/path/to/notes` par le chemin absolu du dossier de vos notes.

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

Pour télécharger le serveur à la demande avec `npx`, utilisez `"command": "npx"` et placez `"-y", "@iwe-org/mcp"` au début de `"args"`. Consultez le [guide de connexion des agents](https://iwe.md/docs/agentic/).

<details>
<summary>Demander à un agent disposant d’un terminal de configurer IWE</summary>

```text
Configure IWE pour mes notes. Installe-le avec brew install iwe-org/iwe/iwe,
npm install -g @iwe-org/iwe ou cargo install iwe iwes iwec. Exécute `iwe init`
dans le dossier de mes notes, puis ajoute le serveur MCP `iwec` en passant
le chemin de ce dossier à `--workspace`.
Documentation : https://iwe.md/docs/agentic/
```

</details>

### Notes dans un espace de travail en ligne

Si vos notes sont sur iwe.md, chaque espace de travail en ligne possède son propre serveur MCP et il n’y a rien à installer. Pour connecter Claude Code, remplacez `your-workspace` par la partie de votre adresse qui précède `.iwe.md` :

```bash
claude mcp add --transport http my-notes https://your-workspace.iwe.md/mcp
```

Exécutez ensuite `/mcp` dans Claude Code, choisissez `my-notes` et connectez-vous. Vous décidez si Claude peut seulement lire vos notes ou aussi les modifier, et vous pouvez le déconnecter depuis la page de votre compte. Pour en savoir plus, consultez le [guide de connexion en ligne](https://iwe.md/docs/using-iwe/connect-your-agent/?ref=readme-online-mcp).

## Applications iWe pour navigateur et Mac

iWe est un éditeur par blocs qui utilise le même moteur Rust que la CLI. Choisissez les raccourcis Modern ou Vim et appuyez sur ⌘K pour ouvrir une note ou créer un lien vers elle. Si vous renommez une note, ses liens sont mis à jour. Les graphiques et les diagrammes Mermaid s’affichent dans la page. Les deux applications sont gratuites et fonctionnent hors ligne.

**Dans le navigateur · [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · sans installation · connexion facultative

Partez d’un espace de travail vide, d’un modèle ou d’un dossier de fichiers Markdown. Les notes restent dans votre navigateur. Connectez-vous pour les stocker dans le cloud, les synchroniser et les publier sur `<name>.iwe.pub`. Vous pouvez les exporter à tout moment au format ZIP.

<a href="https://iwe.md/web/?ref=readme-shot-web"><img src="docs/iwe-web.webp" alt="iWe dans Safari avec un graphique des fonctionnalités par étape au-dessus d’une liste de notes liées" width="820"></a>

**Sur Mac · [Télécharger le DMG](https://iwe.md/app/?ref=readme-download)** · macOS 15 ou version ultérieure · fonctionne hors ligne dans votre propre dossier · prend en charge les modèles locaux · compte facultatif pour la synchronisation

L’application native en SwiftUI modifie directement vos fichiers. Vos autres outils peuvent donc continuer à utiliser le même dossier. Suivez les modifications de Claude Code ou de Codex dans le document ouvert et annulez toute une exécution de l’agent en une seule fois.

<a href="https://iwe.md/app/?ref=readme-shot-mac"><img src="https://iwe.md/images/app/GH-screen-4.png?v=1.31.0" alt="iWe pour Mac avec la note d’une fonctionnalité ouverte et ses propriétés au-dessus du titre" width="820"></a>

### Écrire avec un agent

Demandez un résumé, un plan ou un graphique, et l’agent l’écrit dans votre note. Vous pouvez continuer à écrire dans la même note pendant qu’il travaille. Si vous modifiez tous deux les mêmes mots sur Mac, les vôtres restent et ceux de l’agent sont conservés pour que vous puissiez les examiner.

- **L’agent iWe intégré** nécessite un compte gratuit, mais aucune clé API. Il est actuellement gratuit jusqu’à une limite mensuelle. Dans le navigateur, il fonctionne dans les espaces de travail en ligne.
- **Votre propre clé ou un modèle local :** sur Mac, connectez Anthropic, OpenAI ou OpenRouter, ou exécutez un modèle avec Ollama ou LM Studio.
- **Claude Code, Codex ou Antigravity :** sur Mac, utilisez l’agent que vous avez déjà, avec sa connexion existante.

### Synchroniser vos appareils

La synchronisation est facultative et gratuite. Associez un dossier de votre Mac à un espace de travail en ligne et les modifications circulent dans les deux sens. Ouvrez la même note sur votre Mac et dans un navigateur : ce que vous tapez d’un côté apparaît aussitôt de l’autre, tant que l’enregistrement automatique est activé dans l’application Mac.

Un compte gratuit comprend trois espaces de travail en ligne de 100 Mo chacun. Les images et autres pièces jointes ne sont pas encore synchronisées, et la synchronisation n’est pas chiffrée de bout en bout. [Fonctionnement de la synchronisation](https://iwe.md/docs/using-iwe/sync-your-mac/?ref=readme-sync).

**[Plus de captures d’écran et de vidéos sur iwe.md →](https://iwe.md/app/?ref=readme-video#videos)**

## Modèles d’espaces de travail

Chaque modèle fournit les documents, les schémas et la configuration de départ d’un espace de travail, ainsi que les instructions et les compétences de votre agent. Il s’agit d’un dépôt de fichiers Markdown que vous pouvez consulter avant de l’utiliser.

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — Une base de connaissances pour un projet logiciel, tenue à jour par votre agent de développement. Elle relie produit, spécifications, plans, bugs, versions et retours d’expérience dans un graphe.
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — L’historique des campagnes d’un agent marketing, avec 67 canaux de lancement, un CRM, des publications, des réponses et des prospects.
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — Marc Aurèle, Machiavel et Nietzsche dans un graphe de 843 passages et 331 concepts, dont 42 se retrouvent dans les trois livres.

Clonez le dépôt du modèle et travaillez dans ce dossier avec la CLI ou votre éditeur. Pour démarrer dans iWe, choisissez **New workspace…** dans le [navigateur](https://app.iwe.md/?ref=readme-templates) ou File ▸ New Workspace from Template… sur Mac. Le [catalogue des modèles](https://github.com/iwe-org/templates) en propose d’autres et explique comment soumettre le vôtre.

## CLI

| Commande | Fonction |
|---|---|
| `find` | Recherche en mode approximatif et plein texte, classe les résultats par pertinence et les filtre par métadonnées et relations du graphe |
| `retrieve` | Récupère un document et son contexte lié en un seul appel |
| `tree` | Affiche la hiérarchie à partir de n’importe quel point |
| `update` | Modifie les métadonnées et des blocs ciblés avec vérification avant écriture |
| `schema` | Déduit les schémas de la collection ou valide les documents selon ces schémas |

Récupérez une décision pour voir quelle note l’inclut.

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

La [référence de la CLI](https://iwe.md/docs/cli/) recense toutes les commandes, dont `new`, `extract`, `inline`, `rename`, `delete`, `squash`, `stats`, `normalize` et `export`. Ce dépôt propose aussi des [exemples de workflows](docs/cli-workflows.md).

## Intégration aux éditeurs

Le serveur de langage Markdown d’IWE prend en charge la navigation, les liens entrants, la saisie semi-automatique et la mise en forme. Il met à jour les liens quand vous renommez une note.

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## Participer

Des projets utilisent déjà IWE pour gérer la mémoire de leurs agents ou les graphes d’autres outils. Consultez la [liste des projets](https://github.com/iwe-org/iwe/discussions/362) et ajoutez le vôtre pour que nous sachions ce qu’il ne faut pas casser. La CLI et le serveur MCP sont les deux interfaces d’intégration actuellement prises en charge.

Posez vos questions, signalez des difficultés et partagez vos usages dans [Discussions](https://github.com/iwe-org/iwe/discussions). Vous pouvez aussi signaler un [bug](https://github.com/iwe-org/iwe/issues) ou améliorer la [documentation](docs/).

Si IWE vous est utile, une étoile aidera d’autres personnes à le découvrir.

**Communauté :** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## Licence

Le moteur, la CLI, le serveur de langage et le serveur MCP de ce dépôt sont open source sous [Apache License 2.0](LICENSE-APACHE). Les applications iWe pour Mac et navigateur sont gratuites, mais ne sont pas open source.
