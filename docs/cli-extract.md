# IWE Extract

Extract a section from a document into a new document with an [Inclusion Links](inclusion-links.md).

## Usage

``` bash
iwe extract <KEY> [OPTIONS]
iwe extract -k <KEY> [OPTIONS]
```

## Arguments

| Argument | Description                                    |
| -------- | ---------------------------------------------- |
| `<KEY>`  | Document key containing the section to extract |


## Options

| Flag                | Description                                   |
| ------------------- | --------------------------------------------- |
| `-k, --key <KEY>`   | Same as the positional `<KEY>`                |
| `--section <TITLE>` | Section title to extract (case-insensitive)   |
| `--block <N>`       | Block number to extract (1-indexed)           |
| `--list`            | List all sections with block numbers          |
| `--new-key <KEY>`   | Key for the extracted document, bypassing the action's `key_template`. Fails if the document already exists |
| `--action <NAME>`   | Action name from config to use for extraction |
| `--dry-run`         | Preview changes without writing to disk       |
| `--quiet`           | Suppress progress output                      |
| `-f, --format <FMT>` | Output format: `markdown` (default) or `keys` (print affected document keys, one per line) |


## How It Works

The `extract` command creates a new document from an existing section:

1.  **Select a section** - Use `--list` to see available sections, then select with `--section` or `--block`
2.  **Create new document** - The section content is moved to a new document
3.  **Add inclusion link** - The section is removed from the source and an inclusion link to the new document is added to its parent, before the parent's first subsection
4.  **Adjust headers** - The extracted section becomes the top heading of the new document; headings below it keep their distance from it

## Workflow

The examples on this page assume an extract action with `key_template = "{{slug}}"` (see [Configuration](#configuration)), so the new key is derived from the section title. The stock config written by `iwe init` uses `key_template = "{{id}}"`, which gives a random 8-character key such as `stuzqbdm` instead.

### Step 1: List Available Sections

``` bash
$ iwe extract my-document --list
1: My Document
2: Introduction
3: Getting Started
4: Configuration
5: Advanced Topics
```

### Step 2: Extract by Title or Block Number

``` bash
# By title (case-insensitive, partial match)
$ iwe extract my-document --section "configuration"
Extracting section 'Configuration' to 'configuration'
Done

# By block number (unambiguous)
$ iwe extract my-document --block 4
Extracting section 'Configuration' to 'configuration'
Done
```

## Configuration

The `--action` flag uses extraction settings from `.iwe/config.toml`:

``` toml
[actions]
extract = { type = "extract", title = "Extract", key_template = "{{slug}}", link_type = "markdown" }
```

Without `--action`, the command uses the `extract` action from config. When several `extract` actions are configured, it uses the one whose name sorts first. With no `extract` action, it defaults to:

- `key_template = "{{slug}}"` - URL-friendly version of the section title
- `link_type = "markdown"` - Standard markdown links

### Key Template Variables

See [feature-extract.md](feature-extract.md#template-variables) for all available template variables.

### Explicit Key (`--new-key`)

`--new-key` names the extracted document directly. The key is taken from the workspace root, the same way `iwe rename` takes its new key, and the action's `key_template` is not used. `--action` still selects the link type.

``` bash
$ iwe extract my-document --section "Design" --new-key notes/design --dry-run
Would extract section 'Design' to 'notes/design'
Would update 'my-document'
```

Templates that use `{{id}}` produce a random key on every run, so a dry run can only preview that key when `--new-key` is given. The command fails if a document with that key already exists.

## Output Modes

### Default Output

Shows progress:

``` bash
$ iwe extract my-document --section "Architecture"
Extracting section 'Architecture' to 'architecture'
Done
```

### Dry Run (`--dry-run`)

Preview what would happen:

``` bash
$ iwe extract my-document --section "Design" --dry-run
Would extract section 'Design' to 'design'
Would update 'my-document'
```

### Keys Output (`-f keys`)

Print affected document keys: the new document first, then the source:

``` bash
$ iwe extract my-document --block 3 -f keys
getting-started
my-document
```

## Examples

``` bash
# List all sections with block numbers
iwe extract notes/project --list

# Extract section by title
iwe extract notes/project --section "Architecture"

# Extract section by block number (unambiguous)
iwe extract notes/project --block 2

# Preview changes without writing
iwe extract notes/project --section "Notes" --dry-run

# Use a specific action from config
iwe extract notes/project --section "Design" --action "my-extract"

# Choose the key of the extracted document
iwe extract notes/project --section "Design" --new-key notes/design

# Get keys for scripting
iwe extract notes/project --section "API" -f keys
```

## Use Cases

### Breaking Down Large Documents

Extract sections to create a modular document structure:

``` bash
# See what sections exist
iwe extract large-document --list

# Extract each major section
iwe extract large-document --section "Introduction"
iwe extract large-document --section "Implementation"
iwe extract large-document --section "Testing"
```

### Organizing by Topic

Move related content to dedicated documents:

``` bash
# Preview the extraction
iwe extract project-notes --section "Authentication" --dry-run

# Extract to a dedicated document
iwe extract project-notes --section "Authentication"
```

### Scripting

Use with other commands:

``` bash
# Extract and get the new document key
NEW_KEY=$(iwe extract doc --section "API" -f keys | head -1)
echo "Created: $NEW_KEY"
```

## Error Handling

The command fails with an error if:

- The document does not exist
- No section matches the provided title (with `--section`)
- Multiple sections match the title (use `--block` instead)
- The block number is out of range (with `--block`)
- Must specify `--section`, `--block`, or `--list`
- The `--new-key` document already exists, or the key leaves the workspace

## Key Collision Handling

When the generated key already exists, IWE automatically appends numeric suffixes (keys given with `--new-key` are never suffixed):

1.  First attempt: `architecture.md`
2.  If exists: `architecture-1.md`
3.  If exists: `architecture-2.md`

## Technical Notes

- The extracted heading becomes H1 in the new document (an H2 in the source becomes H1), and headings below it keep their distance from it
- The section is removed from the source; the inclusion link goes into its parent, before the parent's first subsection
- The command uses the same extraction logic as the LSP code action
- Directory structure is preserved based on the source document location
