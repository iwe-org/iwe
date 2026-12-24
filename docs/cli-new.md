# IWE New

Creates a new document from a title — the quick-capture form of document creation. The title is the positional argument, `-c` or piped stdin fills the template's content slot, and `workspace.default_template` picks the template when `-t` is not given.

For composing from named templates with typed variables, or for writing a complete document, see [`iwe create`](cli-create.md). The commands overlap but differ: `iwe create` requires an explicit template name (it never reads `workspace.default_template`), takes no positional title, its template mode never reads stdin, and it normalizes the markdown before writing while `iwe new` writes the rendered template as is.

The table lists the closest `iwe create` form of each `iwe new` call. The output matches when the rendered document is already normalized, and the first row only holds when `workspace.default_template` is unset.

| `iwe new`                          | Closest `iwe create` form                           |
| ---------------------------------- | --------------------------------------------------- |
| `iwe new "My Note"`                | `iwe create --template default --var title="My Note"` |
| `iwe new "Sync" -t meeting`        | `iwe create -t meeting --var title="Sync"`            |
| `iwe new "Ada" --key people/ada`   | `iwe create people/ada -t default --var title="Ada"`  |
| `iwe new "Note" -c "body text"`    | `iwe create -t default --var title="Note" --var body="body text"` |

## Usage

``` bash
iwe new <TITLE> [OPTIONS]
```

## Arguments

- `<TITLE>`: Title for the new document (required)

## Options

- `-t, --template <NAME>`: Template name from config (default: `workspace.default_template`, or "default" when unset)
- `-c, --content <CONTENT>`: Initial content for the document
- `-k, --key <KEY>`: Explicit document key, bypassing the template's key derivation. Subdirectory keys are allowed (e.g. `people/ada`). Omit the file extension.
- `-i, --if-exists <MODE>`: Behavior when file already exists (default: "suffix", or "fail" when `--key` is given)
  - `suffix`: Append `-1`, `-2`, etc. to filename until unique
  - `override`: Overwrite existing file
  - `skip`: Do nothing, exit successfully without output
  - `fail`: Report an error and exit with a non-zero status
- `-e, --edit`: Open created file in `$EDITOR` after creation

Frontmatter is not available on `iwe new` — use [`iwe create`](cli-create.md)'s `--set`.

## Explicit keys

By default the filename is derived from the title (slugified) through the template's `key_template`. Pass `--key` to set the document key yourself and skip that derivation — the title still fills the document body. Use this when the key is a stable identifier drawn from metadata (an entity name, a session date) rather than the title wording.

Because an explicit key asserts an identity, `--key` defaults `--if-exists` to `fail`: creating a document whose key already exists reports an error instead of silently appending a `-1` suffix. Pass `--if-exists skip` or `--if-exists override` to opt into idempotent or forced re-creation.

## What it does

- Creates a new markdown file using the specified template
- Generates filename from the title (slugified)
- Supports content from command-line argument or stdin pipe
- Prints the absolute path of the created file to stdout
- Optionally opens the file in your configured editor

## Template Variables

Templates support the following variables:

- `{{title}}`: The provided title argument
- `{{slug}}`: Slugified title (kebab-case)
- `{{today}}`: Current date (uses `workspace.date_format` for key, `markdown.date_format` for content). Intended for date-only formatting.
- `{{now}}`: Current date/time (uses `workspace.time_format` for key, `markdown.time_format` for content). Falls back to `date_format` if `time_format` is not set. Supports both date specifiers (`%Y`, `%m`, `%d`) and time specifiers (`%H`, `%M`, `%S`).
- `{{id}}`: Random 8-character alphanumeric ID
- `{{content}}`: Content from `-c` option or stdin

## Examples

``` bash
# Create a new note with default template
iwe new "My New Note"
# Creates: my-new-note.md (or my-new-note-1.md if exists)

# Create with content
iwe new "Meeting Notes" --content "Discussed project timeline"

# Pipe content from clipboard (macOS)
pbpaste | iwe new "Clipboard Note"

# Create and open in editor
iwe new "Quick Idea" --edit

# Use a custom template
iwe new "Daily Journal" --template journal

# Overwrite existing file
iwe new "My Note" --if-exists override

# Skip if file exists (useful in scripts)
iwe new "My Note" --if-exists skip

# Create at an explicit key (fails if people/ada already exists)
iwe new "Ada Lovelace" --key people/ada

# Idempotent create at an explicit key
iwe new "Ada Lovelace" --key people/ada --if-exists skip
```

## Configuration

Templates are defined in `.iwe/config.toml`:

``` toml
[workspace]
default_template = "default"  # Optional: set default template

[templates.default]
key_template = "{{slug}}"
document_template = "# {{title}}\n\n{{content}}"

[templates.journal]
key_template = "journal/{{today}}"
document_template = "# {{today}}\n\n{{content}}"
```
