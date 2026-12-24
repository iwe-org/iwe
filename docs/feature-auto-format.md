# Text Structure Normalization / Formatting

IWE provides auto-formatting through the LSP formatting feature. This typically triggers when you save your document (if your editor is configured for format-on-save) or manually via a formatting command.

## What Gets Normalized

### 1. Link Title Updates

Link titles are updated to match the header of the linked document when `refs_text = "normalize"` is set in `.iwe/config.toml`. By default (`refs_text = "preserve"`) link text is kept as written.

**Before:**

``` markdown
See [old title](my-note) for details.
```

**After** (with `refs_text = "normalize"`, if `my-note.md` has header "# My Updated Note"):

``` markdown
See [My Updated Note](my-note) for details.
```

### 2. Header Levels

Header levels are kept as written by default. A document may start at `##` (for example when its title lives in frontmatter) or skip levels, and formatting leaves those headings unchanged:

``` markdown
# Main Document

#### Deep Section

Some content.
```

See [Header Levels](feature-normalization.md) for how nesting is derived from heading levels.

### 3. Ordered List Numbering

Ordered lists are renumbered sequentially from the first item's number, regardless of the numbers on the other items. Set `increment_ordered_list_bullets = false` under `[markdown.formatting]` to repeat the first number on every item instead.

**Before:**

``` markdown
1. First item
5. Second item
3. Third item
```

**After:**

``` markdown
1. First item
2. Second item
3. Third item
```

### 4. List Indentation and Spacing

List structure is normalized with consistent indentation, the configured list marker (`-` by default), and proper newlines.

**Before:**

``` markdown
* Item one
    * Badly indented
  * Inconsistent
* Item two
```

**After:**

``` markdown
- Item one
  - Badly indented
  - Inconsistent
- Item two
```

### 5. Whitespace Cleanup

Excess blank lines and trailing whitespace are cleaned up.

## Usage

### Format on Save

Most editors can be configured to format on save:

- **VS Code**: Enable "Format On Save" in settings
- **Neovim**: Configure autocommand or use plugin like `conform.nvim`
- **Helix**: Set `auto-format = true` in `languages.toml`

### Manual Formatting

Trigger formatting manually:

- **VS Code**: `Shift+Alt+F` / `Shift+Option+F`
- **Neovim**: `:lua vim.lsp.buf.format()`
- **Helix**: `:format`

## Configuration

Whitespace cleanup is always part of formatting. List renumbering can be turned off with `increment_ordered_list_bullets = false` under `[markdown.formatting]`. Link title updates are controlled by `refs_text` and are off by default. The markdown syntax used in the formatted output is configurable in `.iwe/config.toml`.

### Custom Formatting Tokens

You can customize the markdown syntax used during formatting. For example, to use underscores for emphasis and plus signs for lists:

``` toml
[markdown.formatting]
emphasis_token = "_"
strong_token = "__"
list_token = "+"
```

See [Configuration](configuration.md) for all available formatting options.

## Tips

- **Enable format-on-save** for consistent formatting across your workspace
- **Use with version control** to easily review formatting changes
- If you notice unexpected heading levels, check [Header Levels](feature-normalization.md) for how levels are kept and when they change
