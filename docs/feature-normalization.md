# Header Levels

Formatting keeps every heading at the level it was written with. IWE reads nesting from heading levels, but it does not rewrite them: a document that starts at `##`, for example because its title lives in frontmatter, stays at `##`, and skipped levels stay skipped:

``` markdown
---
title: Document Title
---

## First Header

#### Deeper Header
```

is left exactly as it is.

## How nesting is read

A heading nests under the nearest heading before it that has a lower level. A heading with no such heading before it is a top-level section, so in

``` markdown
## First Header

# Second Header
```

both headings are top-level sections, and both keep their levels.

## When levels change

Levels change only when a section moves to a new place in the graph. IWE remembers how many levels each heading sits below its parent, so the headings inside a moved section keep their distance from it:

- **Extract** makes the extracted section the top heading (`#`) of the new document.
- **Inline as section** places the incoming top headings one level below the section that holds the link, or at the level of that section's existing subsections.
- **Squash** does the same for links inside a section. For a link at a document's top level, outside any section, the incoming top headings take the level of the neighbouring top-level heading, or `#` when there is none.
- **Inline as quote** places the incoming top headings at `#` inside the quote.
- **List to sections** gives the new headings the level of the neighbouring heading, or one level below the enclosing section.
- **Block edits** through `iwe update` and the MCP tools place a fragment's top headings one level below the section they are inserted under, or at the level of the section they are inserted next to. Retitling a heading keeps its level. Removing a heading line moves the headings under it to its level.
- **Transform actions** in the editor place the command output's top headings at the level of the section they replace, or of the neighbouring heading when they replace other content.

A heading that would end up deeper than `######` is written as `######`.

## Normalizing levels

To rewrite heading levels from the document structure instead, enable `normalize_header_levels` in `[markdown.formatting]`:

``` toml
[markdown.formatting]
normalize_header_levels = true
```

With this on, every heading is written one level below the section that holds it: top-level headings become `#` and skipped levels are closed up, so

``` markdown
## First Header

#### Deeper Header
```

is written as

``` markdown
# First Header

## Deeper Header
```
