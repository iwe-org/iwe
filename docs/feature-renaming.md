# Files Renaming

IWE provides file renaming through the LSP `rename` refactoring feature. Rename a note through a link to it, and IWE renames the file and updates all references throughout your entire workspace.

## How It Works

When you trigger a rename with the cursor on a link to a note:

1.  **Rename the file** - The linked file is renamed to your specified name
2.  **Update all references** - Every link pointing to the old filename is updated to use the new name
3.  **Preserve link titles** - Link display text remains unchanged

This ensures your knowledge graph stays consistent without manual search-and-replace operations.

Rename is only available on a link (or a footnote label, which renames the footnote within the document). Anywhere else in the document the editor reports that there is nothing to rename. The new key must not be empty, must stay inside the workspace, and must not belong to an existing document.

## Usage

### In Your Editor

1.  Place the cursor on a link to the note you want to rename
2.  Trigger the LSP rename command:
    - **VS Code**: `F2` or right-click and select "Rename Symbol"
    - **Neovim**: `:lua vim.lsp.buf.rename()` or your configured keybinding
    - **Helix**: `space` + `r`
3.  Enter the new key (the editor pre-fills the current link target)
4.  Confirm the rename

### Example

**Before renaming:**

`old-topic.md`:

``` markdown
# Old Topic

Some content here.
```

`index.md`:

``` markdown
# Index

See [Old Topic](old-topic) for details.
Check also [Old Topic](old-topic) in another context.
```

**After renaming `old-topic` to `new-topic` with the cursor on one of the links:**

`new-topic.md`:

``` markdown
# Old Topic

Some content here.
```

`index.md`:

``` markdown
# Index

See [Old Topic](new-topic) for details.
Check also [Old Topic](new-topic) in another context.
```

Note that the link text ("Old Topic") is preserved while the link target is updated.

## Command Line Usage

You can also rename documents using the CLI:

``` bash
# Basic rename
iwe rename old-topic new-topic

# Preview changes first
iwe rename old-topic new-topic --dry-run

# Get affected document keys
iwe rename old-topic new-topic -f keys
```

See [IWE Rename](cli-rename.md) for full documentation.

## Benefits

- **Safe refactoring** - No broken links after renaming
- **Bulk updates** - All references updated in a single operation
- **Undo support** - Most editors support undoing the rename operation
