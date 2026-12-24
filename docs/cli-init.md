# IWE Init

Initializes the current directory as an IWE project.

`init` scans the existing markdown files, fits the configuration to what it finds, and writes `.iwe/config.toml`. Detection covers the workspace directory, source format, link style and path conventions, date formats, key naming, search language, and the markdown formatting tokens. Every value is labelled `detected`, `assumed`, or `overridden`, and each detected value is written with a comment citing its evidence. Nothing outside `.iwe/` is touched unless agent artifacts or `--okf` are opted into.

## Usage

``` bash
iwe init [OPTIONS]
```

## Options

| Flag                        | Description                                                                                  |
| --------------------------- | -------------------------------------------------------------------------------------------- |
| `-y, --auto`                | Write the detected configuration without prompting                                           |
| `--dry-run`                 | Print the proposed configuration and evidence, write nothing                                 |
| `--defaults`                | Write the static default template, skipping detection                                        |
| `--json`                    | Print a machine-readable report; combines with `--auto` and `--dry-run`                       |
| `--okf`                     | Scaffold an Open Knowledge Format v0.2 bundle (see below)                                    |
| `--workspace <DIR>`         | Subdirectory holding the markdown files                                                      |
| `--link-format <FMT>`       | Link format to write: `markdown` or `wiki`                                                   |
| `--refs-extension <EXT>`    | File extension written inside markdown links                                                 |
| `--format <FMT>`            | Source format for the workspace: `markdown` or `djot`                                        |
| `--date-format <FMT>`       | Date format used for keys of date-named documents                                            |

The per-setting overrides (`--workspace`, `--link-format`, `--refs-extension`, `--format`, `--date-format`) apply on top of detection in every mode.

## Interactive prompt

At a terminal, `init` shows the detected settings next to the iwe defaults — only the rows where they differ — with the number of files `iwe normalize` would rewrite under each column. Answer `y` (or press Enter) to write the detected settings, `n` to write the defaults, or `q` to quit without writing. With no terminal attached, `init` behaves as `--auto`.

When the directory has an `AGENTS.md` or `CLAUDE.md`, a `.mcp.json`, or a `.claude/` directory, the prompt also asks whether to add an iwe section to `AGENTS.md` and register the MCP server in `.mcp.json`; answering `y` writes both. Without that confirmation (for example under `--auto`), `init` prints the section and the snippet instead of writing them. With a `.claude/` directory it also offers to enable Claude memory.

## What It Creates

``` text
.iwe/
└── config.toml
```

The `.iwe/` directory marks the project root and stores configuration files.

`--okf` also writes the three conformance schemas into `.iwe/schemas/` (`okf.yaml` for concept documents, `okf-index.yaml` and `okf-log.yaml` for the reserved `index.md` and `log.md` files), binds them in the configuration, sets `refs_extension` to `.md` so links resolve outside iwe, and creates a bundle-root `index.md` carrying `okf_version` when none exists. An explicit `--refs-extension` still wins. `iwe schema validate` then checks conformance.

## Default Configuration

In an empty directory, `iwe init -y` (or `iwe init --defaults` anywhere) writes:

``` toml
format = "markdown"
version = 4

[workspace]
date_format = "%Y-%m-%d"
path = ""

[markdown]
date_format = "%b %d, %Y"
refs_extension = ""
refs_path = "relative"
refs_text = "preserve"
wiki_link_path = "preserve"

[markdown.formatting]

[djot]
date_format = "%b %d, %Y"
refs_extension = ""
refs_path = "relative"
refs_text = "preserve"

[djot.formatting]

[completion]
link_format = "markdown"

[search]
language = "english"

[templates.default]
document_template = """
# {{title}}

{{content}}"""
key_template = "{{slug}}"

[commands.default]
run = "claude -p"
timeout_seconds = 120

[actions.emoji]
command = "default"
input_template = """
Here's a text that I'm going to ask you to edit. The text is marked with {{context_start}} {{context_end}} tags.

- The part you'll need to update is marked with {{update_start}} {{update_end}} tags.
- You can't replace entire text, your answer will be inserted in between {{update_start}} {{update_end}} tags.
- Add a relevant emoji one per list item (prior to list item text), header (prior to header text) or paragraph. Keep the text otherwise unchanged.
- Don't include the {{update_start}} {{update_end}} tags in your answer.

{{context_start}}

{{context}}

{{context_end}}
"""
title = "Emojify"
type = "transform"

[actions.expand]
command = "default"
input_template = """
Here's a text that I'm going to ask you to edit. The text is marked with {{context_start}}{{context_end}} tag.

The part you'll need to update is marked with {{update_start}}{{update_end}}.

{{context_start}}

{{context}}

{{context_end}}

- You can't replace entire text, your answer will be inserted in place of the {{update_start}}{{update_end}}. Don't include the {{context_start}}{{context_end}} and {{context_start}}{{context_end}} tags in your output.
- Preserve the links in the text. Do not return list item "-" or header "#" prefix

Expand the text you need to update, generate a couple paragraphs.
"""
title = "Expand"
type = "transform"

[actions.extract]
key_template = "{{id}}"
link_type = "markdown"
title = "Extract"
type = "extract"

[actions.extract_all]
key_template = "{{id}}"
link_type = "markdown"
title = "Extract all subsections"
type = "extract_all"

[actions.inline_quote]
inline_type = "quote"
keep_target = false
title = "Inline quote"
type = "inline"

[actions.inline_section]
inline_type = "section"
keep_target = false
title = "Inline section"
type = "inline"

[actions.keywords]
command = "default"
input_template = """
Here's a text that I'm going to ask you to edit. The text is marked with {{context_start}}{{context_end}} tag.

The part you'll need to update is marked with {{update_start}}{{update_end}}.

{{context_start}}

{{context}}

{{context_end}}

- You can't replace entire text, your answer will be inserted in place of the {{update_start}}{{update_end}}. Don't include the {{context_start}}{{context_end}} and {{context_start}}{{context_end}} tags in your output.

Mark most important keywords with bold using ** markdown syntax. Keep the text unchanged!
"""
title = "Keywords"
type = "transform"

[actions.link]
key_template = "{{id}}"
link_type = "markdown"
title = "Link"
type = "link"

[actions.rewrite]
command = "default"
input_template = """
Here's a text that I'm going to ask you to edit. The text is marked with {{context_start}}{{context_end}} tag.

The part you'll need to update is marked with {{update_start}}{{update_end}}.

{{context_start}}

{{context}}

{{context_end}}

- You can't replace entire text, your answer will be inserted in place of the {{update_start}}{{update_end}}. Don't include the {{context_start}}{{context_end}} and {{context_start}}{{context_end}} tags in your output.
- Preserve the links in the text. Do not return list item "-" or header "#" prefix

Your goal is to rewrite a given text to improve its clarity and readability. Ensure the language remains personable and not overly formal. Focus on simplifying language, organizing sentences logically, and removing ambiguity while maintaining a conversational tone.
"""
title = "Rewrite"
type = "transform"

[actions.sort]
reverse = false
title = "Sort A-Z"
type = "sort"

[actions.sort_desc]
reverse = true
title = "Sort Z-A"
type = "sort"

[actions.today]
document_template = """
# {{today}}

{{content}}
"""
key_template = "{{today}}"
title = "Add Date"
type = "attach"

[schemas]
```

## Configuration Options

### Workspace Section

| Option             | Default    | Description                                                   |
| ------------------ | ---------- | ------------------------------------------------------------- |
| `path`             | `""`       | Subdirectory containing markdown files (empty = project root) |
| `date_format`      | `%Y-%m-%d` | Format for dates in document keys                             |
| `default_template` | `null`     | Template name `iwe new` uses when `-t` is not given           |


### Markdown Section

| Option               | Default     | Description                                                       |
| -------------------- | ----------- | ----------------------------------------------------------------- |
| `refs_extension`     | `""`        | File extension to append to references (e.g., `.md`)              |
| `refs_path`          | `relative`  | How markdown link paths are written: `relative` or `absolute`     |
| `date_format`        | `%b %d, %Y` | Format for dates displayed in documents                           |
| `wiki_link_path`     | `preserve`  | How wiki link paths are written: `preserve`, `full`, or `short`   |


### Completion Section

| Option               | Default | Description                                                                       |
| -------------------- | ------- | --------------------------------------------------------------------------------- |
| `link_format`        | `markdown` | Link style for completions: `markdown` or `wiki` (overridden by a typed `[`/`[[`) |
| `min_prefix_length`  | `0`     | Characters required in the search query before completions appear                 |
| `trigger_characters` | `["[", "^"]` | Characters that open the completion popup in the editor                           |


## Examples

``` bash
iwe init
iwe init --auto
iwe init --dry-run
iwe init --dry-run --json
iwe init --auto --link-format wiki --workspace notes
iwe init --defaults
iwe init --okf
```

A non-interactive run prints a scan summary, any warnings, and how many files `iwe normalize` would rewrite:

``` text
2 files here · 1 wiki links
initialized .iwe/config.toml
iwe normalize would rewrite 0/2 files
try: iwe find --fuzzy <query> · iwe stats
```

## Customization

After initialization, edit `.iwe/config.toml` to:

- Store markdown files in a subdirectory: set `workspace.path = "docs"`
- Use wiki-style links: set `completion.link_format = "wiki"`
- Change completion trigger characters: set `completion.trigger_characters = ["[", "+"]`
- Define custom templates for document creation
- Configure AI-powered actions with custom commands

## Re-initialization

Running `iwe init` in an already-initialized project writes nothing. It prints `already initialized — inspect .iwe/config.toml` to stderr and exits with code 2.

## Exit codes

| Code | Meaning                                        |
| ---- | ---------------------------------------------- |
| `0`  | Configuration written, or dry run completed    |
| `1`  | Any other failure                              |
| `2`  | Already initialized                            |
