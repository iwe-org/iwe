# Inlay Hints

Inlay hints are visual annotations that appear inline within your document, providing contextual information without requiring navigation. IWE provides two types of inlay hints.

## Note Header Hints

At the top of each document, IWE displays information about the note's position in your knowledge graph.

### What's Shown

- **Parent document titles**: One `↖Title` hint for each document that includes this note with an [inclusion link](inclusion-links.md)
- **Links counter**: A `‹N›` hint, where N is the number of documents that link to this note with inline links

### Example

When viewing `project-ideas.md`:

```
                                    ↖Index ‹3›
# Project Ideas

Your content here...
```

This tells you that "Index" includes this document and 3 documents link to it with inline links.

## Inclusion Hints

When viewing an [Inclusion Links](inclusion-links.md), inlay hints show which notes directly reference the linked content.

### What's Shown

- **Parent notes list**: One `↖Title` for each document (other than the current one) that includes the referenced note

### Example

``` markdown
# Daily Notes

[Meeting Notes](meeting-2024)           ↖Index ↖Journal
```

The hint `↖Index ↖Journal` shows that the linked note is also included from the "Index" and "Journal" documents.

## Enabling Inlay Hints

### VS Code

Inlay hints should work automatically. If not visible, check:

1.  Open Settings (`Ctrl+,` / `Cmd+,`)
2.  Search for "inlay hints"
3.  Enable "Editor: Inlay Hints"

### Neovim

Enable inlay hints in your LSP configuration:

``` lua
vim.lsp.inlay_hint.enable(true)
```

Or toggle with a keybinding:

``` lua
vim.keymap.set('n', '<leader>ih', function()
  vim.lsp.inlay_hint.enable(not vim.lsp.inlay_hint.is_enabled())
end)
```

### Helix

Inlay hints are disabled by default. Enable them in `config.toml`:

``` toml
[editor.lsp]
display-inlay-hints = true
```

## Benefits

- **Context at a glance**: Understand note relationships without navigating away
- **Track connections**: See how many documents link to the current note
- **Navigate hierarchy**: Understand where content fits in your knowledge structure
