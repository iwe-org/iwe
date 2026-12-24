# Text Manipulation

IWE offers actions for context-aware transformations on your notes. These actions are available through your editor's code actions menu (usually `Ctrl+.` or `Cmd+.`).

## List to Sections

Convert the top-level list around the cursor into a series of headers/sections. Each top-level list item becomes a section header at the level of the neighbouring sections; its nested items stay a list under the new header.

### Example

**Before:**

``` markdown
# Topics

- Project A
  - Details about project A
  - More info
- Project B
  - Details about project B
```

**After:**

``` markdown
# Topics

## Project A

- Details about project A
- More info

## Project B

- Details about project B
```

### When to Use

- Converting brainstorm lists into structured documents
- Expanding outline notes into full sections
- Promoting list items to top-level content

## Section to List

Wrap the section under the cursor into a single-item list. The section header becomes the list item; the section's paragraphs stay paragraphs inside that item. Other sections are not changed.

### Example

**Before** (cursor on `## Project A`):

``` markdown
# Topics

## Project A

Details about project A

## Project B

Details about project B
```

**After:**

``` markdown
# Topics

- Project A

  Details about project A

## Project B

Details about project B
```

### When to Use

- Condensing a detailed section into a list item
- Moving a section into an outline
- Reorganizing document structure

## Change List Type

Toggle between bullet lists and ordered (numbered) lists.

### Example

**Before (bullet list):**

``` markdown
- First item
- Second item
- Third item
```

**After (ordered list):**

``` markdown
1. First item
2. Second item
3. Third item
```

### When to Use

- Converting unordered lists to numbered steps
- Changing numbered lists back to bullet points
- Adjusting list style based on content type

## Sort List Items

Sort list items alphabetically. Sorting is a configured action; set `reverse = true` to sort Z-A. The action is not offered when the list is already in the configured order.

``` toml
[actions.sort]
type = "sort"
title = "Sort A-Z"
reverse = false
```

### Example

**Before:**

``` markdown
- Zebra
- Apple
- Mango
- Banana
```

**After:**

``` markdown
- Apple
- Banana
- Mango
- Zebra
```

### When to Use

- Organizing alphabetical lists (glossaries, indexes)
- Sorting task lists
- Maintaining consistent ordering

## Usage

1.  Place your cursor on the list or section you want to transform
2.  Open the code actions menu:
    - **VS Code**: `Ctrl+.` / `Cmd+.`
    - **Neovim**: `:lua vim.lsp.buf.code_action()`
    - **Helix**: `space` + `a`
3.  Select the desired transformation from the menu
