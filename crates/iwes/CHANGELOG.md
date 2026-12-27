# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.41.1](https://github.com/iwe-org/iwe/compare/iwes-v0.41.0...iwes-v0.41.1) - 2026-12-27

Workspace version bump — no user-visible changes in this crate.

## [0.41.0](https://github.com/iwe-org/iwe/compare/iwes-v0.40.0...iwes-v0.41.0) - 2026-12-24

### Changed
- The link action creates the new note in the source document's folder, like extract (previously at the workspace root)
- Document symbols are returned as a nested tree to clients that support it (previously always a flat list)

### Fixed
- The link action's key template supports `{{parent.title}}`, `{{parent.slug}}`, `{{parent.key}}` and the `{{source.*}}` variables, like extract (previously these variables were not available)
- The document outline lists every header in document order, nested at any depth, including the title, a second top-level section and headers after leading text (previously several were missing and the order was reversed)
- Code actions from the config appear sorted by name (previously in random order)

## [0.40.0](https://github.com/iwe-org/iwe/compare/iwes-v0.39.1...iwes-v0.40.0) - 2026-12-20

### Changed
- Uses less memory: graph nodes are smaller and the search index stores term counts instead of every word

## [0.39.1](https://github.com/iwe-org/iwe/compare/iwes-v0.39.0...iwes-v0.39.1) - 2026-12-15

### Fixed
- Formatting keeps an ordered list that does not start at 1 as a list when it follows text inside a list item (previously formatting twice joined it into the text)
- Formatting and rename keep list items that start with a nested list, quote, table or heading as they are (previously list numbers, formatting, link URLs, table alignment and heading markers were lost)
- Links inside a quote or table at the start of a list item are found and updated on rename

## [0.39.0](https://github.com/iwe-org/iwe/compare/iwes-v0.38.0...iwes-v0.39.0) - 2026-12-13

### Added
- `table_padding` formatting option: set it to `false` in `[markdown.formatting]` to format tables without padding cells to the column width

### Changed
- Building from source now requires Rust 1.100 (previously 1.82)

### Fixed
- Formatting adds a backslash only where a character would otherwise change the meaning (previously underscores in names, blanks like `____`, spaced asterisks and a number such as `7.` at the start of a wrapped line were escaped)

## [0.38.0](https://github.com/iwe-org/iwe/compare/iwes-v0.37.0...iwes-v0.38.0) - 2026-12-06

### Changed
- Formatting keeps heading levels as written; extract, inline and list-to-sections keep the levels inside the moved section and fit its top headings to their new place (previously every document was re-leveled to start at `#` with no gaps)
- Folded section text shows the heading's real level, also for headings inside list items, quotes and footnotes
- Document formatting keeps hard line breaks by default and writes them as a trailing `\` unless `line_break_style = "spaces"` is set; set `preserve_line_breaks = false` to join the lines as before (previously hard breaks were replaced with a space)

### Fixed
- Transform action output that starts with a heading keeps the level of the section it replaces (previously heading levels were recomputed from the nesting depth)
- Block updates and transform actions keep footnote references as `[^label]` (previously written as escaped text `\[^label]`)
- Transform actions read the command output in the workspace format (previously always read as markdown)
- Block updates keep the rest of the block as written and reject payloads they cannot place (previously text could be rewritten, dropped or duplicated)
- Delete and inline code actions turn plain `[[key]]` links to the removed document into the key text (previously the link was removed together with its text)
- Extract code action is offered on top-level headings, placing the link at the top of the document (previously it was not offered)

## [0.37.0](https://github.com/iwe-org/iwe/compare/iwes-v0.36.1...iwes-v0.37.0) - 2026-12-01

### Added
- Go to definition, hover, find references, completion, rename and folding for footnotes

### Changed
- `^` is a default completion trigger character, so footnote labels are offered after `[^` (previously only `[`)
- A footnote definition of several words is read as a footnote (previously a plain paragraph), so formatting reformats its continuation lines

### Fixed
- Code block language is written right after the fence, e.g. ```` ```lang ```` (previously ```` ``` lang ````)
- Formatting a note leaves a paragraph that starts with a `*` glued to a word unchanged on repeated runs (previously it switched between `\*` and `*` every time)
- Formatting keeps footnote references and definitions (previously a one-word definition was turned into a link and lost)
- Extract and inline code actions keep footnote definitions with the text that references them

## [0.36.1](https://github.com/iwe-org/iwe/compare/iwes-v0.36.0...iwes-v0.36.1) - 2026-11-29

### Changed
- Symlinked notes are no longer loaded or reloaded from disk (previously a symlink could expose files outside the workspace)

## [0.36.0](https://github.com/iwe-org/iwe/compare/iwes-v0.35.1...iwes-v0.36.0) - 2026-11-27

### Fixed
- Link completions and the link action add the file extension for notes with a letter after the last dot in the name, so the inserted link points to the note (previously the link had no extension and did not lead to the note)
- Wiki links to notes with a dot in the name are recognized as links to those notes (previously they were taken for file links)
- Go to definition opens the right file for notes whose own name ends in `.md` (previously it opened the note without the `.md`)

## [0.35.1](https://github.com/iwe-org/iwe/compare/iwes-v0.35.0...iwes-v0.35.1) - 2026-11-24

### Fixed
- A config file from an older version that can't be updated (read-only, or owned by another user) is now used as-is with a warning (previously the server failed to start)

## [0.35.0](https://github.com/iwe-org/iwe/compare/iwes-v0.34.0...iwes-v0.35.0) - 2026-11-21

### Changed
- Formatting of djot documents follows the `increment_ordered_list_bullets` setting for ordered lists (previously items were always numbered in sequence)

### Fixed
- Workspace symbol search finds a single Chinese, Japanese or Korean character inside longer text (previously only a character standing on its own was found)
- Files changed outside the editor are read once they finish saving (previously a file caught mid-save could be loaded empty or cut short)
- Formatting keeps blank lines at the start and end of a code block (previously they were dropped)
- Formatting writes a code block whose info string contains a backtick with a `~~~` fence (previously it got a backtick fence that is not valid markdown)
- Formatting keeps the start number of an ordered list, so a list starting at `3.` stays at `3.` (previously it was renumbered from `1.`)

## [0.34.0](https://github.com/iwe-org/iwe/compare/iwes-v0.33.0...iwes-v0.34.0) - 2026-11-19

### Fixed
- Workspace symbol search matches different forms of a word in Russian, Greek, Arabic and Tamil, and in more cases for accented languages such as French, Portuguese and Turkish (previously stemming silently did nothing for non-Latin scripts)
- Workspace symbol search finds words inside Chinese, Japanese and Korean text, and no longer matches unrelated Chinese characters that sound the same

## [0.33.0](https://github.com/iwe-org/iwe/compare/iwes-v0.32.0...iwes-v0.33.0) - 2026-11-11

### Fixed
- Inline code action on a reference to the same document no longer crashes the server
- Completion, hover and link text no longer show a document title after the edit that removed it
- Formatting no longer turns escaped characters into markup, such as `\#` or `\>` in a list item becoming a heading or quote, or `\[[x]]` becoming a wiki link
- Formatting writes a lone `*` in a paragraph that also has emphasis as `\*`, so existing documents may change once on the next format
- Formatting keeps indentation inside a code block that starts a list item
- Link action and link completion write `#` in a document name as `%23`, so the link points to that document instead of a fragment
- Formatting keeps two-space line breaks inside block quotes
- Formatting keeps frontmatter that is not valid YAML as written instead of replacing it with `{}`
- Formatting no longer treats a `---` block in the middle of a document as frontmatter, which replaced the real frontmatter and dropped the text between the dashes
- Rename to a name that differs only in letter case from another document is refused instead of overwriting that document on case-insensitive file systems
- Rename and extract actions refuse keys with an empty segment or a segment starting with `.`, which created hidden files that disappeared from the workspace
- Formatting of djot documents keeps a code block that contains a backtick fence
- Formatting of djot documents keeps empty task items and the text of description list terms and table captions (previously dropped)
- An invalid date or time format in the config is reported when the server starts instead of crashing a code action later
- A request that fails inside the server, such as one for an `untitled:` document, gets an error response instead of leaving the editor waiting forever
- Inline code actions that delete the inlined document also remove the other links to it from the current document
- Formatting keeps escaped `&amp;`-style entities, `\<https://...>`, `\![alt](...)` and `\[` before a link literal, and keeps non-breaking spaces
- Formatting keeps two adjacent lists separate instead of merging them into one
- Formatting of djot tables no longer adds a backslash before `|` inside code spans on every format
- Formatting of djot documents keeps escaped list markers and `\:::` literal, and keeps raw blocks such as `=latex` as raw blocks
- A document change with several full-text changes keeps the last one instead of the first
- Link completion after a `[` or `[[` glued to the preceding text replaces only from the bracket, so the text before it, such as CJK text without spaces, is kept
- Rename on a wiki link reads the new name from the workspace root, like wiki links themselves, instead of from the current document's folder, and an empty name is refused instead of renaming the target to the folder name
- Open, change, save and delete notifications for files outside the workspace or with another extension are ignored instead of adding documents under made-up keys that point to files that do not exist
- Formatting keeps the title of external links and images instead of dropping it

## [0.32.0](https://github.com/iwe-org/iwe/compare/iwes-v0.31.0...iwes-v0.32.0) - 2026-11-07

### Fixed
- HTML comment lines (`<!-- note -->`) after a paragraph, heading, list item or quote are kept when a document is formatted or changed by a code action (previously dropped)
- HTML blocks such as `<div>`, `<details>` and `<script>` are kept as written when a document is formatted or changed by a code action (previously dropped)
- Text written as `\<tag>` stays escaped when a document is formatted instead of turning into a real HTML tag

## [0.31.0](https://github.com/iwe-org/iwe/compare/iwes-v0.30.0...iwes-v0.31.0) - 2026-11-05

### Fixed
- Wiki embeds (`![[image.png]]`) are kept as written when a document is formatted or updated by a code action (previously rewritten as Markdown images)
- Link destinations containing spaces, such as links created by extract with a title-based key, are written as `<path with spaces>` so they stay valid Markdown
- Email autolinks (`<name@example.com>`) are kept as written when a document is formatted (previously rewritten as a broken relative link)
- Inline section code action no longer pastes the inlined document's frontmatter into the body as a `---` block

## [0.30.0](https://github.com/iwe-org/iwe/compare/iwes-v0.29.3...iwes-v0.30.0) - 2026-11-02

Workspace version bump — no user-visible changes in this crate.

## [0.29.3](https://github.com/iwe-org/iwe/compare/iwes-v0.29.2...iwes-v0.29.3) - 2026-10-28

Workspace version bump — no user-visible changes in this crate.

## [0.29.2](https://github.com/iwe-org/iwe/compare/iwes-v0.29.1...iwes-v0.29.2) - 2026-10-28

### Fixed
- A note deleted and recreated outside the editor could disappear from the server until it was changed again
- A note closed in the editor could briefly show outdated content

## [0.29.1](https://github.com/iwe-org/iwe/compare/iwes-v0.29.0...iwes-v0.29.1) - 2026-10-24

### Fixed
- Rename keeps `#section` anchors in wiki links such as `[[note#section]]` (previously these links were left pointing at the old name)
- Wiki links with a `#section` anchor now resolve to the note for go to definition, backlinks and other features

## [0.29.0](https://github.com/iwe-org/iwe/compare/iwes-v0.28.0...iwes-v0.29.0) - 2026-10-20

### Changed

- Lower memory use when loading large workspaces

### Fixed

- `textDocument/formatting` keeps text that follows a code block, horizontal rule or heading inside a list item with no blank line between them (previously the text was dropped, or merged into the heading)

## [0.28.0](https://github.com/iwe-org/iwe/compare/iwes-v0.27.0...iwes-v0.28.0) - 2026-10-17

### Changed

- The sort code action and completion ordering use locale-aware collation: case and accents no longer split a list, `Note 2` sorts before `Note 10` and emoji are ignored except to break ties
- The collation language comes from `workspace.locale` in `.iwe/config.toml`, falling back to the system locale and then English

### Fixed

- `workspace.locale` and `markdown.locale` values with a `@` modifier such as `de_DE@euro` now format dates in that language (previously they fell back to POSIX)

## [0.27.0](https://github.com/iwe-org/iwe/compare/iwes-v0.26.1...iwes-v0.27.0) - 2026-10-16

### Added

- `workspace/inlayHint/refresh` is sent when a document is created or removed

### Changed

- Backlinks, references and inlay hints follow wiki links to notes created, moved or removed after the linking note was opened (previously stale until the linking note was edited)
- Rename sends no edits for notes whose wiki links still point at the moved note, and rewritten wiki links use the shortest name that resolves (was the full path)
- Rename rewrites a `[[Name]]` link to another note that would otherwise start pointing at the renamed note, so it keeps its target

## [0.26.1](https://github.com/iwe-org/iwe/compare/iwes-v0.26.0...iwes-v0.26.1) - 2026-10-08

Workspace version bump — no user-visible changes in this crate.

## [0.26.0](https://github.com/iwe-org/iwe/compare/iwes-v0.25.0...iwes-v0.26.0) - 2026-10-07

### Fixed

- Formatting keeps a link to a directory as written (`[docs](docs/)` no longer becomes `[docs](docs.md)`) and keeps code spans and emphasis inside link text instead of flattening them to plain words.

## [0.25.0](https://github.com/iwe-org/iwe/compare/iwes-v0.24.2...iwes-v0.25.0) - 2026-10-02

### Changed

- The `[library]` configuration table is now `[workspace]`; the server reads the document path, date formats, locale and frontmatter title from it. A config that still says `[library]` keeps working.

## [0.24.2](https://github.com/iwe-org/iwe/compare/iwes-v0.24.1...iwes-v0.24.2) - 2026-09-20

### Fixed

- The server no longer crashes when the workspace holds a flat document — a note with a few hundred headings, paragraphs or list items in a row and no nesting used to abort it during load.

## [0.24.1](https://github.com/iwe-org/iwe/compare/iwes-v0.24.0...iwes-v0.24.1) - 2026-09-16

### Fixed

- Rename rejects a new name that resolves outside the workspace. Previously the graph kept a key such as `../note` while the file was created inside the workspace, and the links written for it dangled after a reload.
- Go to definition returns no location for a link that resolves outside the workspace (previously it pointed the editor at a path above the workspace root).

## [0.24.0](https://github.com/iwe-org/iwe/compare/iwes-v0.23.2...iwes-v0.24.0) - 2026-09-08

Workspace version bump — no user-visible changes in this crate.

## [0.23.2](https://github.com/iwe-org/iwe/compare/iwes-v0.23.1...iwes-v0.23.2) - 2026-09-08

### Fixed
- `textDocument/formatting` no longer turns a wrapped paragraph into a list, quote, heading, code block or HTML when `wrap_column` moves a marker such as `-`, `#`, `>`, `1.`, ```` ``` ````, `~~~`, `<div>` or a lone `---` to the start of a line — those markers are escaped now, and the HTML case used to drop the rest of the paragraph

## [0.23.1](https://github.com/iwe-org/iwe/compare/iwes-v0.23.0...iwes-v0.23.1) - 2026-09-06

### Fixed
- Go-to-definition, hover and code actions skip links with a URI scheme (`tel:`, `ftp:`, `file:`, …) instead of treating them as document references
- Wikilinks resolve regardless of case, so `[[target]]` opens `Target.md`
- `textDocument/formatting` keeps existing line breaks when `wrap_column` and `preserve_newlines` are both set (the two options together used to collapse a paragraph into a single reflowed block)
- `textDocument/formatting` applies `preserve_newlines` and `wrap_column` to djot documents, which previously ignored both
- `textDocument/formatting` no longer turns an escaped block marker at the start of a djot paragraph (`\- `, `\# `, `\> `, `1\. `, `\|`) into a real list, heading, quote or table

## [0.23.0](https://github.com/iwe-org/iwe/compare/iwes-v0.22.0...iwes-v0.23.0) - 2026-08-30

Workspace version bump — no user-visible changes in this crate.

## [0.22.0](https://github.com/iwe-org/iwe/compare/iwes-v0.21.0...iwes-v0.22.0) - 2026-08-29

Workspace version bump — no user-visible changes in this crate.

## [0.21.0](https://github.com/iwe-org/iwe/compare/iwes-v0.20.1...iwes-v0.21.0) - 2026-08-29

Workspace version bump — no user-visible changes in this crate.

## [0.20.1](https://github.com/iwe-org/iwe/compare/iwes-v0.20.0...iwes-v0.20.1) - 2026-08-24

Workspace version bump — no user-visible changes in this crate.

## [0.20.0](https://github.com/iwe-org/iwe/compare/iwes-v0.19.1...iwes-v0.20.0) - 2026-08-23

### Changed
- The server refuses to start when `.iwe/config.toml` contains unknown keys, reporting the parse error (previously unknown keys were silently ignored)

## [0.19.1](https://github.com/iwe-org/iwe/compare/iwes-v0.19.0...iwes-v0.19.1) - 2026-08-14

Workspace version bump — no user-visible changes in this crate.

## [0.19.0](https://github.com/iwe-org/iwe/compare/iwes-v0.18.1...iwes-v0.19.0) - 2026-08-07

Workspace version bump — no user-visible changes in this crate.

## [0.18.1](https://github.com/iwe-org/iwe/compare/iwes-v0.18.0...iwes-v0.18.1) - 2026-08-02

### Fixed
- Links to a hub document in a parent directory keep their target when a document is reformatted — a link from `a/b.md` to `a.md` stays `../a` (previously it was emptied).
- Renaming a document updates links inside table cells, which used to keep pointing at the old document.

## [0.18.0](https://github.com/iwe-org/iwe/compare/iwes-v0.17.0...iwes-v0.18.0) - 2026-08-01

### Fixed
- Bulk filesystem changes no longer stall the server. Adding or deleting many files at once — for example when a package manager rewrites a dependency tree — rebuilds the search index once for the whole batch instead of once per file, turning an operation that ran for minutes at full CPU into one that finishes in well under a second.
- Files that the initial scan skips are no longer picked up while watching. Changes under directories excluded by `.gitignore` or `.ignore`, such as `node_modules`, are now ignored at runtime too, so they can no longer appear in completions, symbols, or link resolution.

### Changed
- The search index is rebuilt when a search actually needs it, or after a short idle pause, rather than immediately on every document change (previously every keystroke in a large project triggered a full rebuild).

## [0.17.0](https://github.com/iwe-org/iwe/compare/iwes-v0.16.0...iwes-v0.17.0) - 2026-07-28

Workspace version bump — no user-visible changes in this crate.

## [0.16.0](https://github.com/iwe-org/iwe/compare/iwes-v0.15.0...iwes-v0.16.0) - 2026-07-26

### Added
- The server now watches the project directory and refreshes its in-memory documents when files change on disk — created, edited, or removed — so edits made by the `iwe` CLI or other tools are picked up without restarting the server.

### Changed
- The server now respects editor ownership of open documents: filesystem changes are applied only to documents that are not open in the editor, and a document is re-read from disk when it is closed (previously the last change won, whether it came from the editor or the disk).

### Fixed
- External file changes are no longer ignored, preventing the server from overwriting on-disk edits with its own stale copy of a document. Previously only file deletions reported by the editor were noticed; creations and edits were dropped.
- A file changed on disk can no longer overwrite unsaved editor edits, and the server's own save can no longer revert a just-typed buffer — changes to open documents are ignored until the document is closed.
- Closing a document without saving now discards its unsaved edits from the server's in-memory state (previously they lingered until the next external change).
- A file renamed on disk by an external tool no longer leaves a stale document under the old name.

## [0.15.0](https://github.com/iwe-org/iwe/compare/iwes-v0.14.0...iwes-v0.15.0) - 2026-07-22

Workspace version bump — no user-visible changes in this crate.

## [0.14.0](https://github.com/iwe-org/iwe/compare/iwes-v0.13.0...iwes-v0.14.0) - 2026-07-21

### Fixed
- Opening a document with an indented HTML block no longer crashes the server.

## [0.13.0](https://github.com/iwe-org/iwe/compare/iwes-v0.12.0...iwes-v0.13.0) - 2026-07-15

Workspace version bump — no user-visible changes in this crate.

## [0.12.0](https://github.com/iwe-org/iwe/compare/iwes-v0.11.0...iwes-v0.12.0) - 2026-07-12

### Added
- `refs_text` markdown option — set to `normalize` to make document formatting rewrite each markdown link's text to the linked document's title; `preserve` (default) keeps the text as written.

### Changed
- Document formatting keeps markdown link text as written by default (previously each link's text was rewritten to the linked document's title on format).

## [0.11.0](https://github.com/iwe-org/iwe/compare/iwes-v0.10.0...iwes-v0.11.0) - 2026-07-10

Workspace version bump — no user-visible changes in this crate.

## [0.10.0](https://github.com/iwe-org/iwe/compare/iwes-v0.9.0...iwes-v0.10.0) - 2026-07-09

### Added
- `refs_path` markdown option — `absolute` makes document formatting and link completion write links as root-absolute paths (`/dir/note.md`) instead of paths relative to the linking document.

### Fixed
- Root-absolute links (a leading `/`) and links carrying a `#fragment` now resolve from any directory, so backlinks, go-to-definition, and completions see references that were previously dropped unless the linking file sat at the library root.
- The link code action writes the new link relative to the current document and honors the `refs_path` setting — previously it wrote the target's full library path, producing a broken link when invoked from a document in a subdirectory.

## [0.9.0](https://github.com/iwe-org/iwe/compare/iwes-v0.8.0...iwes-v0.9.0) - 2026-07-09

Workspace version bump — no user-visible changes in this crate.

## [0.8.0](https://github.com/iwe-org/iwe/compare/iwes-v0.7.0...iwes-v0.8.0) - 2026-07-07

### Changed
- Workspace-symbol search fuses fuzzy matching with BM25 full-text relevance (over document title and body) using Reciprocal Rank Fusion, so a query term in a document's body can lift it above an equally-fuzzy result.

## [0.7.0](https://github.com/iwe-org/iwe/compare/iwes-v0.6.1...iwes-v0.7.0) - 2026-07-03

Workspace version bump — no user-visible changes in this crate.

## [0.6.1](https://github.com/iwe-org/iwe/compare/iwes-v0.6.0...iwes-v0.6.1) - 2026-07-03

### Fixed

- Renaming a wiki link (`[[target]]` or `[[target|label]]`) now selects the target for editing instead of an empty spot at the closing brackets.
- Positions in a document that starts with an empty frontmatter (`---` / `---`) are no longer shifted up by two lines, so goto-definition, hover, rename, and code actions land on the right line.
- A failed rename (for example when the target file name is already taken) is now returned as a proper LSP error response instead of an empty success, so the editor surfaces the message to the user instead of silently doing nothing.
- Link completion no longer leaves a stray `[` behind when the cursor sits after trailing spaces; the completion is inserted at the cursor instead of overwriting part of an earlier word.
- Find references invoked on a link now reports references to the linked document (rather than the current document) when the request asks to include the declaration.
- An unknown LSP request now returns a `MethodNotFound` error instead of panicking the request handler and leaving the client waiting for a response that never arrives.
- Formatting a document that is not part of the library (a file outside the library path, or a brand-new unsaved file) no longer crashes the server; it returns no edits.
- A transform action environment value that contains non-ASCII characters no longer crashes code action resolution.
- A long editing session on a document that contains a table no longer grows the server's memory without bound; the table's lines are released each time the document is re-parsed.

### Removed

- The advertised `workspace/executeCommand` capability, which offered an unimplemented `generate` command that had no handler.

## [0.6.0](https://github.com/iwe-org/iwe/compare/iwes-v0.5.0...iwes-v0.6.0) - 2026-06-27

### Added
- `preserve_newlines` config option keeps each line of a paragraph on its own line when formatting instead of joining them with spaces, so documents written with one sentence per line (semantic line breaks) survive format-on-save (default off).

### Fixed
- Formatting a djot document no longer collapses nested or multi-paragraph list items into the parent item; the blank line separating them is kept so the list structure survives format-on-save.
- The server no longer crashes when parsing a djot document that contains a reference link definition or a definition list.
- Formatting keeps the word boundary at a hard line break instead of running the surrounding words together.
- Formatting preserves djot task list checkboxes (`- [ ]` / `- [x]`), display math (`$$`), and autolinks (`<url>`) instead of mangling them.

## [0.5.0](https://github.com/iwe-org/iwe/compare/iwes-v0.4.0...iwes-v0.5.0) - 2026-06-23

### Added
- `format = "djot"` in the configuration makes the server read, format, and write [djot](https://djot.net/) documents and map file URIs using the `.dj` extension (default remains `markdown` with `.md`).

### Fixed
- The server no longer leaks memory as documents are edited and saved; each update used to retain the previous version's graph data, growing memory without bound over a long session.

## [0.4.0](https://github.com/iwe-org/iwe/compare/iwes-v0.3.2...iwes-v0.4.0) - 2026-06-22

### Fixed

- Documents with Windows line endings are no longer stripped of their frontmatter when edited or saved, and code action ranges no longer drift one column per line on such documents.
- Renaming a link target in a document inside a subfolder no longer deletes the target file and replaces it with an empty one; the new file is written to the correct folder with the original content, and backlinks are updated to a valid path.
- Formatting and code actions no longer turn escaped literal text into live Markdown; an escaped `\*text\*`, `\#`, or `\[label\](url)` keeps its escapes, and a list item written as `\[ \]` is no longer rewritten into a task checkbox.

## [0.3.2](https://github.com/iwe-org/iwe/compare/iwes-v0.3.1...iwes-v0.3.2) - 2026-06-05

### Fixed
- Editing a large document no longer pins the server at 100% CPU; each `textDocument/didChange` reparses the document, and the parser's offset-to-position mapping is no longer quadratic.

## [0.3.1](https://github.com/iwe-org/iwe/compare/iwes-v0.3.0...iwes-v0.3.1) - 2026-06-03

### Fixed
- File URLs are now emitted with a lowercased Windows drive letter (`C:` becomes `c:`) so URIs returned by the server match the casing editors use; drive-letter normalization previously had no effect on Windows.

## [0.3.0](https://github.com/iwe-org/iwe/compare/iwes-v0.2.0...iwes-v0.3.0) - 2026-06-02

### Added
- `markdown.wiki_link_path` config option (`preserve` | `full` | `short`, default `preserve`) controls how completion, the create-link code action, and normalize-on-format write the path inside a wiki link: `preserve` keeps each link as typed, `full` emits the full key path (`[[folder/target]]`), and `short` emits the shortest unambiguous suffix. Completion and create-link, which have no original link to preserve, emit the full key path under `preserve`.

### Changed

- Normalize-on-format now recognizes task-list markers in list items (`- [ ]`, `- [x]`) and normalizes `[X]` to lowercase `[x]`

### Fixed
- Wiki link shortening no longer rewrites a link whose target is missing from the workspace onto an unrelated document that happens to share the file name; such links keep their full path.
## [0.2.0](https://github.com/iwe-org/iwe/compare/iwes-v0.1.10...iwes-v0.2.0) - 2026-06-02

### Added
- `markdown.formatting.ordered_list_content_indent` and `markdown.formatting.bullet_list_content_indent` config options control the minimum indentation of list item content in normalize-on-format output (accepts `2`–`4`); set either to `4` for MkDocs-style alignment (`1.  item` / `-   item` with 4-space continuation)

### Fixed
- Hover, go-to-definition, and find-references for wiki links (`[[name]]`) now resolve the target by basename anywhere in the workspace rather than relative to the current file's folder, so a wiki link in a nested folder finds its target in another folder.

### Changed
- Completion and the create-link code action now insert wiki links in their shortest unambiguous form (e.g. `[[target]]` instead of `[[folder/target]]`), and normalize-on-format rewrites existing wiki links to that form.

## [0.1.10](https://github.com/iwe-org/iwe/compare/iwes-v0.1.9...iwes-v0.1.10) - 2026-05-30

### Fixed

- `textDocument/definition`, `textDocument/hover`, and `textDocument/rename` now recognize links inside table cells; navigating from a `[[wiki]]` or `[text](link)` reference in a table previously returned an empty result.
- `textDocument/foldingRange` includes the final line of a multi-line block (such as a table) at the end of a document without a trailing newline, and a two-line blockquote is now foldable.
- `textDocument/hover`, `textDocument/definition`, and `textDocument/rename` now locate links correctly when the line contains emoji or other astral-plane characters; link positions are interpreted as UTF-16 code units per the LSP default (previously a link after an emoji could not be hit because positions were counted as Unicode scalars).

## [0.1.9](https://github.com/iwe-org/iwe/compare/iwes-v0.1.8...iwes-v0.1.9) - 2026-05-27

### Fixed

- `textDocument/definition` and `textDocument/hover` now resolve links correctly in documents containing multi-byte characters (previously returned empty results due to byte-vs-character offset mismatch)

## [0.1.8](https://github.com/iwe-org/iwe/compare/iwes-v0.1.7...iwes-v0.1.8) - 2026-05-23

### Added

- `textDocument/formatting` honors three new `[markdown.formatting]` options: `wrap_column` wraps paragraphs at the configured column, `preserve_line_breaks` keeps hard line breaks instead of dropping them, and `line_break_style` (`"backslash"` | `"spaces"`, default `"backslash"`) selects how preserved breaks are emitted.

## [0.1.7](https://github.com/iwe-org/iwe/compare/iwes-v0.1.6...iwes-v0.1.7) - 2026-05-20

### Added

- `completion.trigger_characters` config option — list of characters advertised to the editor as completion triggers. Defaults to `["["]`.

### Changed

- `textDocument/completion` returns link completions as a `text_edit` whose range covers any leading `[` or `[[` the user typed, so the editor replaces those brackets instead of duplicating them. `[` produces a markdown link, `[[` produces a wiki link regardless of `completion.link_format`; when no bracket precedes the cursor, `completion.link_format` still selects the shape. The range also swallows a trailing `]` (or `]]`) directly after the cursor, so editors with bracket auto-pairing don't leave a stray closing bracket behind.
- `completion.min_prefix_length` default lowered from `3` to `0`, so completions appear as soon as the editor requests them (matching the new `[` trigger). Users who relied on the old behavior should set `min_prefix_length = 3` explicitly.

### Removed

- The hardcoded `+` completion trigger character. Editors that want it can opt in by setting `completion.trigger_characters = ["+"]` (or include it alongside other triggers).

## [0.1.6](https://github.com/iwe-org/iwe/compare/iwes-v0.1.5...iwes-v0.1.6) - 2026-05-17

### Fixed

- `custom.link` code action and `textDocument/completion` no longer panic on lines containing multi-byte UTF-8 characters; LSP `Position.character` values are interpreted as UTF-16 code units per the LSP spec and converted to byte offsets before slicing the line

## [0.1.5](https://github.com/iwe-org/iwe/compare/iwes-v0.1.4...iwes-v0.1.5) - 2026-05-16

### Fixed

- LSP-driven document writes preserve links to non-markdown files (e.g. `.pdf`, `.html`) instead of appending the configured `refs_extension`

## [0.1.4](https://github.com/iwe-org/iwe/compare/iwes-v0.1.3...iwes-v0.1.4) - 2026-05-15

Workspace version bump — no user-visible changes in this crate.

## [0.1.3](https://github.com/iwe-org/iwe/compare/iwes-v0.1.2...iwes-v0.1.3) - 2026-05-05

### Fixed

- `textDocument/rename` no longer panics when invoked on a link whose target key is missing from the graph (broken link); the request now returns no edit.

## [0.1.2](https://github.com/iwe-org/iwe/compare/iwes-v0.1.1...iwes-v0.1.2) - 2026-05-04

### Changed

- Filter expressions in routed query operations accept the natural form `{type: tracker, $or: [...]}` — bare field keys may be mixed with `$and`/`$or`/`$nor`/`$key`/graph operators at document-matching positions, combining via implicit AND (previously rejected).

### Removed

- Top-level `$not` in routed query filters. `$not` is now field-level only (matching MongoDB); use `$nor: [filter]` for document-level negation. Top-level `$not` returns a parse-time error pointing to `$nor`.

## [0.1.1](https://github.com/iwe-org/iwe/compare/iwes-v0.1.0...iwes-v0.1.1) - 2026-05-03

Workspace version bump — no user-visible changes in this crate.

## [0.1.0](https://github.com/iwe-org/iwe/compare/iwes-v0.0.70...iwes-v0.1.0) - 2026-05-01

### Added

- Query routing on the LSP server — clients can run filter, find, count, update, and delete operations over the workspace using the new query language

## [0.0.70](https://github.com/iwe-org/iwe/compare/iwes-v0.0.69...iwes-v0.0.70) - 2026-04-25

### Added

- Add time format in addition to date format ([#268](https://github.com/iwe-org/iwe/pull/268))

### Other

- Update readme

## [0.0.69](https://github.com/iwe-org/iwe/compare/iwes-v0.0.68...iwes-v0.0.69) - 2026-04-23

### Added

- Custom Markdown formatting ([#266](https://github.com/iwe-org/iwe/pull/266))

## [0.0.68](https://github.com/iwe-org/iwe/compare/iwes-v0.0.67...iwes-v0.0.68) - 2026-04-22

### Added

- Add min prefix length for completions ([#262](https://github.com/iwe-org/iwe/pull/262))

## [0.0.66](https://github.com/iwe-org/iwe/compare/iwes-v0.0.65...iwes-v0.0.66) - 2026-04-04

### Added

- List broken links in the stats command output  ([#252](https://github.com/iwe-org/iwe/pull/252))
- Enable code actions for inline links ([#248](https://github.com/iwe-org/iwe/pull/248))
- Go to definition for external URL's ([#247](https://github.com/iwe-org/iwe/pull/247))

### Other

- CI test stability fix

## [0.0.65](https://github.com/iwe-org/iwe/compare/iwes-v0.0.64...iwes-v0.0.65) - 2026-03-28

### Added

- Local dates and time components in the templates ([#245](https://github.com/iwe-org/iwe/pull/245))

## [0.0.64](https://github.com/iwe-org/iwe/compare/iwes-v0.0.63...iwes-v0.0.64) - 2026-03-25

### Added

- Add LSP folding ranges ([#235](https://github.com/iwe-org/iwe/pull/235))

## [0.0.63](https://github.com/iwe-org/iwe/compare/iwes-v0.0.62...iwes-v0.0.63) - 2026-03-20

### Added

- Search by document title, parent document titles and the document key instead of document path ([#231](https://github.com/iwe-org/iwe/pull/231))

### Other

- Removing unwarp's for stability and code style improvements ([#229](https://github.com/iwe-org/iwe/pull/229))

## [0.0.62](https://github.com/iwe-org/iwe/compare/iwes-v0.0.61...iwes-v0.0.62) - 2026-03-19

### Added

- CLI commands for graph transformations ([#227](https://github.com/iwe-org/iwe/pull/227))

### Other

- release v0.0.61 ([#224](https://github.com/iwe-org/iwe/pull/224))
- CI build fix

## [0.0.61](https://github.com/iwe-org/iwe/compare/iwes-v0.0.60...iwes-v0.0.61) - 2026-03-16

### Other

- CI build fix

### Changed

- **BREAKING**: Replace LLM API integration with CLI-based transformations

  Transform actions now execute external CLI commands instead of making direct API calls to LLM providers. This change removes the burden of maintaining API client code and eliminates direct external API calls from IWE. Users are likely to already have CLI AI tools pre-configured with API keys and preferences, making integration seamless. Any CLI-based AI tool can be used: `claude`, `aichat`, `llm`, `sgpt`, or custom scripts.

  - Renamed `[models]` config section to `[commands]`
  - Transform actions now use `command` field instead of `model`
  - Transform actions now use `input_template` field instead of `prompt_template`
  - Removed `context` field from transform actions
  - Commands execute via `sh -c` with input piped to stdin
  - Configuration version bumped to 3 (auto-migration from v2)

### Removed

- Removed `reqwest` dependency (no longer needed for HTTP API calls)
- Removed LLM API client code
- Removed `prompt_key_prefix` configuration option

## [0.0.60](https://github.com/iwe-org/iwe/compare/iwes-v0.0.59...iwes-v0.0.60) - 2026-01-14

### Added

- Preview linked note with LSP hover ([#207](https://github.com/iwe-org/iwe/pull/207))

## [0.0.59](https://github.com/iwe-org/iwe/compare/iwes-v0.0.58...iwes-v0.0.59) - 2026-01-10

### Other

- update Cargo.lock dependencies

## [0.0.57](https://github.com/iwe-org/iwe/compare/iwes-v0.0.56...iwes-v0.0.57) - 2025-12-09

### Added

- Add wiki style links completion ([#199](https://github.com/iwe-org/iwe/pull/199))

### Other

- Move functionality search from library to server ([#188](https://github.com/iwe-org/iwe/pull/188))

## [0.0.56](https://github.com/iwe-org/iwe/compare/iwes-v0.0.55...iwes-v0.0.56) - 2025-11-11

### Fixed

- Backlinks to the files with unicode chars in the file name ([#185](https://github.com/iwe-org/iwe/pull/185))
- Rename operation should keep the title of the link ([#184](https://github.com/iwe-org/iwe/pull/184))

### Other

- Lint fixes ([#182](https://github.com/iwe-org/iwe/pull/182))

## [0.0.55](https://github.com/iwe-org/iwe/compare/iwes-v0.0.54...iwes-v0.0.55) - 2025-10-28

### Fixed

- Use configured reference extension for links auto complete ([#176](https://github.com/iwe-org/iwe/pull/176))

## [0.0.54](https://github.com/iwe-org/iwe/compare/iwes-v0.0.53...iwes-v0.0.54) - 2025-10-17

### Added

- Remove files from the index on delete ([#170](https://github.com/iwe-org/iwe/pull/170))

## [0.0.53](https://github.com/iwe-org/iwe/compare/iwes-v0.0.52...iwes-v0.0.53) - 2025-10-16

### Other

- update Cargo.lock dependencies

## [0.0.52](https://github.com/iwe-org/iwe/compare/iwes-v0.0.51...iwes-v0.0.52) - 2025-10-14

### Other

- update Cargo.lock dependencies

## [0.0.50](https://github.com/iwe-org/iwe/compare/iwes-v0.0.49...iwes-v0.0.50) - 2025-10-13

### Added

- Create link from selected text ([#164](https://github.com/iwe-org/iwe/pull/164))

## [0.0.49](https://github.com/iwe-org/iwe/compare/iwes-v0.0.48...iwes-v0.0.49) - 2025-10-13

### Added

- Link the word under cursor ([#160](https://github.com/iwe-org/iwe/pull/160))

## [0.0.47](https://github.com/iwe-org/iwe/compare/iwes-v0.0.46...iwes-v0.0.47) - 2025-09-23

### Added

- Add title slug to the extracted file name template ([#154](https://github.com/iwe-org/iwe/pull/154))

## [0.0.46](https://github.com/iwe-org/iwe/compare/iwes-v0.0.45...iwes-v0.0.46) - 2025-09-20

### Added

- Extract all config support ([#151](https://github.com/iwe-org/iwe/pull/151))
- Extract code action config ([#149](https://github.com/iwe-org/iwe/pull/149))

### Other

- Update dependencies ([#148](https://github.com/iwe-org/iwe/pull/148))

## [0.0.45](https://github.com/iwe-org/iwe/compare/iwes-v0.0.44...iwes-v0.0.45) - 2025-09-13

### Added

- Add Inline code action config with optional removal of the inlined file and references to it ([#145](https://github.com/iwe-org/iwe/pull/145))

## [0.0.44](https://github.com/iwe-org/iwe/compare/iwes-v0.0.43...iwes-v0.0.44) - 2025-09-07

### Added

- Honor .gitignore files ([#141](https://github.com/iwe-org/iwe/pull/141))
- Delete note updating all references ([#140](https://github.com/iwe-org/iwe/pull/140))
- Add sort code action for lists sorting ([#139](https://github.com/iwe-org/iwe/pull/139))

## [0.0.43](https://github.com/iwe-org/iwe/compare/iwes-v0.0.42...iwes-v0.0.43) - 2025-09-05

### Added

- Add --verbose flag for CLI and more debug logs ([#137](https://github.com/iwe-org/iwe/pull/137))

## [0.0.42](https://github.com/iwe-org/iwe/compare/iwes-v0.0.41...iwes-v0.0.42) - 2025-09-04

### Fixed

- Inlay hints request for non existent file crashes the server ([#135](https://github.com/iwe-org/iwe/pull/135))

## [0.0.41](https://github.com/iwe-org/iwe/compare/iwes-v0.0.40...iwes-v0.0.41) - 2025-09-01

### Added

- Backlinks for the block-reference under cursor ([#130](https://github.com/iwe-org/iwe/pull/130))

### Fixed

- Do not remove extensions from local links ([#132](https://github.com/iwe-org/iwe/pull/132))

## [0.0.40](https://github.com/iwe-org/iwe/compare/iwes-v0.0.39...iwes-v0.0.40) - 2025-08-31

### Added

- Customizable "Attach" code action for documents linking ([#128](https://github.com/iwe-org/iwe/pull/128))

## [0.0.39](https://github.com/iwe-org/iwe/compare/iwes-v0.0.38...iwes-v0.0.39) - 2025-08-28

### Fixed

- Code action should not remove YAML metadata ([#127](https://github.com/iwe-org/iwe/pull/127))

## [0.0.38](https://github.com/iwe-org/iwe/compare/iwes-v0.0.37...iwes-v0.0.38) - 2025-08-28

### Fixed

- Inline links extension formatting bug fix ([#123](https://github.com/iwe-org/iwe/pull/123))

## [0.0.37](https://github.com/iwe-org/iwe/compare/iwes-v0.0.36...iwes-v0.0.37) - 2025-08-27

### Added

- Include/exclude headers structure in DOT exports ([#120](https://github.com/iwe-org/iwe/pull/120))

### Fixed

- Ignore non alphanumeric chars in search ([#119](https://github.com/iwe-org/iwe/pull/119))

## [0.0.36](https://github.com/iwe-org/iwe/compare/iwes-v0.0.35...iwes-v0.0.36) - 2025-08-24

### Added

- Backlinks inlay hints ([#117](https://github.com/iwe-org/iwe/pull/117))

## [0.0.33](https://github.com/iwe-org/iwe/compare/iwes-v0.0.32...iwes-v0.0.33) - 2025-06-07

### Fixed

- Fix panic in case of quote in list item ([#105](https://github.com/iwe-org/iwe/pull/105))

## [0.0.31](https://github.com/iwe-org/iwe/compare/iwes-v0.0.30...iwes-v0.0.31) - 2025-04-06

### Added

- Triggering LLM queries using LSP completions ([#97](https://github.com/iwe-org/iwe/pull/97))

## [0.0.29](https://github.com/iwe-org/iwe/compare/iwes-v0.0.28...iwes-v0.0.29) - 2025-03-29

### Fixed

- List item with dual dash "- -" causing panic ([#92](https://github.com/iwe-org/iwe/pull/92))

## [0.0.28](https://github.com/iwe-org/iwe/compare/iwes-v0.0.27...iwes-v0.0.28) - 2025-03-30

### Added

- Custom LLM code actions support for context aware updates ([#90](https://github.com/iwe-org/iwe/pull/90))

## [0.0.27](https://github.com/iwe-org/iwe/compare/iwes-v0.0.26...iwes-v0.0.27) - 2025-03-08

### Added

- Tables support ([#77](https://github.com/iwe-org/iwe/pull/77))

## [0.0.26](https://github.com/iwe-org/iwe/compare/iwes-v0.0.25...iwes-v0.0.26) - 2025-02-25

### Fixed

- Use relative paths in code actions ([#73](https://github.com/iwe-org/iwe/pull/73))

## [0.0.25](https://github.com/iwe-org/iwe/compare/iwes-v0.0.24...iwes-v0.0.25) - 2025-02-24

### Added

- Sub-directories support ([#71](https://github.com/iwe-org/iwe/pull/71))

## [0.0.22](https://github.com/iwe-org/iwe/compare/iwes-v0.0.21...iwes-v0.0.22) - 2025-02-17

### Added

- Better search results ([#61](https://github.com/iwe-org/iwe/pull/61))
- Helix specific lsp client handling

## [0.0.21](https://github.com/iwe-org/iwe/compare/iwes-v0.0.20...iwes-v0.0.21) - 2025-02-17

### Added

- better search results (#61)

## [0.0.20](https://github.com/iwe-org/iwe/compare/iwes-v0.0.19...iwes-v0.0.20) - 2025-02-17

### Added

- LSP search with fuzzy matching and page-rank (#56)

## [0.0.19](https://github.com/iwe-org/iwe/compare/iwes-v0.0.18...iwes-v0.0.19) - 2025-02-16

### Added

- wiki links support (#52)
