# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.41.1](https://github.com/iwe-org/iwe/compare/iwec-v0.41.0...iwec-v0.41.1) - 2026-12-27

### Fixed
- `iwe_find` and `iwe_retrieve` edge lists (`includes`, `includedBy`, `referencedBy`) name every section that links to a document, in a stable order, so the same `key` can appear more than once (previously only one section was listed, and which one could change between runs)

## [0.41.0](https://github.com/iwe-org/iwe/compare/iwec-v0.40.0...iwec-v0.41.0) - 2026-12-24

### Changed
- Relational filters in `iwe_find`, `iwe_query` and the other tools that take a filter skip only the document itself, not every document matching `match` (previously every matching document was dropped from the result)

### Fixed
- `iwe_attach` formats `{{today}}` and `{{now}}` with the configured date format, time format and locale (previously keys always used `%Y-%m-%d` and `{{now}}` matched `{{today}}`)
- `iwe_attach` list mode and the config resource list actions and templates sorted by name (previously in random order)

## [0.40.0](https://github.com/iwe-org/iwe/compare/iwec-v0.39.1...iwec-v0.40.0) - 2026-12-20

### Changed
- Uses less memory: the graph no longer keeps a copy of every note's text, and the search index stores term counts instead of every word
- The `iwe://documents/{key}` resource returns the note rendered from the graph (previously the file text as written)

## [0.39.1](https://github.com/iwe-org/iwe/compare/iwec-v0.39.0...iwec-v0.39.1) - 2026-12-15

### Fixed
- Document updates keep an ordered list that does not start at 1 as a list when it follows text inside a list item (previously it could be joined into the text)
- Document updates keep list items that start with a nested list, quote, table or heading as they are (previously list numbers, formatting, link URLs, table alignment and heading markers were lost)
- Links inside a quote or table at the start of a list item are found and updated on rename

## [0.39.0](https://github.com/iwe-org/iwe/compare/iwec-v0.38.0...iwec-v0.39.0) - 2026-12-13

### Added
- `table_padding` formatting option: set it to `false` in `[markdown.formatting]` to write tables without padding cells to the column width

### Changed
- `iwe_update` on a missing document names `iwe_create` in its error (previously only `Document '<key>' not found`), and its description says it does not create documents
- `iwe_find` description tells agents to pass search text as `fuzzy` or `lexical`, since there is no `query` argument
- Building from source now requires Rust 1.100 (previously 1.82)

### Fixed
- Written documents get a backslash only where a character would otherwise change the meaning (previously underscores in names, blanks like `____`, spaced asterisks and a number such as `7.` at the start of a wrapped line were escaped)

## [0.38.0](https://github.com/iwe-org/iwe/compare/iwec-v0.37.0...iwec-v0.38.0) - 2026-12-06

### Added
- `iwe_stats` returns `brokenAnchors` and `brokenAnchorCount` for links whose `#anchor` matches no heading in the target note
- `iwe_extract` `new_key` parameter to choose the key of the extracted document
- `iwe_extract` `action` parameter to use a configured extract action's key template and link type

### Changed
- Block edits place inserted headings one level below the section they go under, or at the level of the section they are placed next to, and keep the levels inside the inserted content (previously heading levels were recomputed from the nesting depth)
- `iwe_normalize` keeps hard line breaks by default; set `preserve_line_breaks = false` to join the lines as before (previously hard breaks were replaced with a space)

### Fixed
- `iwe_update` block edits keep footnote references as `[^label]` (previously written as escaped text `\[^label]`)
- `iwe_update` text replacement keeps the rest of the block as written: djot syntax, inline comments and escaped characters at the start of a paragraph
- `iwe_update` rejects a text replacement that is no longer a single block of the same kind, and payloads that carry frontmatter or redefine an existing footnote label (previously text was silently dropped or duplicated)
- Deleting a document turns plain `[[key]]` links to it into the key text (previously the link was removed together with its text)
- `iwe_extract` works on top-level headings, placing the link at the top of the document (previously it failed with "Cannot extract top-level document section")

## [0.37.0](https://github.com/iwe-org/iwe/compare/iwec-v0.36.1...iwec-v0.37.0) - 2026-12-01

### Added
- `footnote` block kind in `$blocks` and the `$footnote` operator in `iwe_query` and `iwe_update` block filters

### Changed
- A footnote definition of several words is read as a footnote (previously a plain paragraph), so writes reformat its continuation lines

### Fixed
- Code block language is written right after the fence, e.g. ```` ```lang ```` (previously ```` ``` lang ````)
- `iwe_find` tool description names the arguments the tool accepts (previously it pointed clients to `query` and `roots`, which the tool rejects)
- `iwe_update`, `iwe_normalize` and `iwe_query` updates keep footnote references and definitions (previously a one-word definition was turned into a link and lost)
- `iwe_extract`, `iwe_inline` and `iwe_squash` keep footnote definitions with the text that references them and rename clashing labels

## [0.36.1](https://github.com/iwe-org/iwe/compare/iwec-v0.36.0...iwec-v0.36.1) - 2026-11-29

### Changed
- Symlinked notes are no longer loaded and tools refuse to write through a symlinked file or folder (previously a symlink could read or overwrite files outside the workspace)
- `iwe_create` fails when the key's file is a symlink or sits in a symlinked folder, including with `if_exists: "skip"` (previously it skipped the note or wrote through the link)

## [0.36.0](https://github.com/iwe-org/iwe/compare/iwec-v0.35.1...iwec-v0.36.0) - 2026-11-27

### Fixed
- Renaming a note updates links and wiki links to notes with a dot in the name (previously some of them were not found)

## [0.35.1](https://github.com/iwe-org/iwe/compare/iwec-v0.35.0...iwec-v0.35.1) - 2026-11-24

### Fixed
- Tools refuse arguments they don't declare and list the accepted ones (previously a misspelled argument was ignored, so `iwe_retrieve` with `key` instead of `keys` returned an empty result)
- A config file from an older version that can't be updated (read-only, or owned by another user) is now used as-is with a warning (previously the server failed to start)

## [0.35.0](https://github.com/iwe-org/iwe/compare/iwec-v0.34.0...iwec-v0.35.0) - 2026-11-21

### Fixed
- `iwe_query` lexical search finds a single Chinese, Japanese or Korean character inside longer text (previously only a character standing on its own was found)
- Files changed outside the server are read once they finish saving (previously a file caught mid-save could be loaded empty or cut short)
- Written documents keep blank lines at the start and end of a code block (previously they were dropped)
- Written documents use a `~~~` fence for a code block whose info string contains a backtick (previously it got a backtick fence that is not valid markdown)
- Written documents keep the start number of an ordered list, so a list starting at `3.` stays at `3.` (previously it was renumbered from `1.`)
- `iwe_query` update block content is read as djot in a djot workspace (previously it was read as markdown, so `*strong*` became `_emphasis_`)
- Keys that keep a document extension, such as `page.md` for a file named `page.md.md`, select that document in `iwe_find`, `iwe_delete`, `iwe_retrieve`, `iwe_update`, `iwe_rename`, `iwe_attach` and other tools that take a key (previously the extension was stripped again and the tool acted on `page`)
- `iwe_normalize` writes a document whose key keeps a document extension back to its own file (previously it could overwrite the file of the key without the extension)
- `iwe_query` update with a block operation that matches nothing, or a `$set` to the value a field already has, leaves the document untouched and out of `changed` (previously every matched document was listed and could be rewritten with formatting changes)
- `iwe_find` `refs_to` and `refs_from` select documents linked to a key that keeps a document extension, such as `page.md` (previously the extension was stripped and the tool used `page`)
- `iwe_retrieve` `exclude` removes edges to exactly the excluded document when keys keep a document extension (previously edges to `page` and `page.md` were confused)

## [0.34.0](https://github.com/iwe-org/iwe/compare/iwec-v0.33.0...iwec-v0.34.0) - 2026-11-19

### Changed
- `iwe_retrieve` results include each document's frontmatter as a `frontmatter` object, and `frontmatter: false` leaves it out (previously frontmatter was never shown)
- `iwe_retrieve` `exclude` also removes the excluded keys from every edge list (previously they were still listed there with their titles)

### Fixed
- `iwe_query` lexical search matches different forms of a word in Russian, Greek, Arabic and Tamil, and in more cases for accented languages such as French, Portuguese and Turkish (previously stemming silently did nothing for non-Latin scripts)
- `iwe_query` lexical search finds words inside Chinese, Japanese and Korean text, and no longer matches unrelated Chinese characters that sound the same
- A write that fails part way through restores the files it already changed (previously the earlier changes stayed on disk)

## [0.33.0](https://github.com/iwe-org/iwe/compare/iwec-v0.32.0...iwec-v0.33.0) - 2026-11-11

### Fixed
- `iwe_query` delete with several matched documents now removes every link to them; previously only the links to the last one were cleaned up when they shared a parent
- Inline tool on a reference to the same document returns an error instead of crashing
- `iwe_query` filters with an empty mapping such as `status: {}` match only documents whose field is an empty mapping (previously they matched every document)
- Tools that report document titles no longer show a title after the document stopped having one
- `iwe_query` update with `$insertAfter` on an empty `$section` inserts after the section instead of nesting the new block inside it
- `iwe_query` update with `$delete` of every item in a list no longer leaves an extra blank line
- `iwe_query` update that changes fields fails on a document whose frontmatter is not valid YAML instead of dropping the old fields
- Rename and extract tools keep the original document when the new file cannot be created (previously the original was already deleted)
- Rename tool to a name that differs only in letter case from another document fails instead of overwriting that document on case-insensitive file systems
- Create, rename and extract tools reject keys with an empty segment or a segment starting with `.`, such as `dir/` or `.`, which created hidden files that disappeared from the workspace
- Rename and extract tools fail instead of overwriting a file that exists on disk but is not in the loaded graph
- An invalid date or time format in the config is reported when the server starts instead of crashing a tool call later
- Squash tool stops at a link back to a document it is already expanding, so cyclic references finish quickly instead of repeating content
- `iwe_query` update with `$replace` or `$insertAfter` on `$header` acts on each header instead of the whole section when every block under it also matches
- Inline tool that deletes the inlined document also removes the other links to it from the source document
- Squash tool keeps content in its original order and writes headings deeper than six levels as level six instead of plain text
- Fuzzy search in `iwe_find` and `iwe_retrieve` ignores letter case, so a query with capitals still matches

## [0.32.0](https://github.com/iwe-org/iwe/compare/iwec-v0.31.0...iwec-v0.32.0) - 2026-11-07

### Added
- `$comment` block predicate in `iwe_query` filters matches blocks by their HTML comments (a comment line right after the block, or an inline comment in its text)
- `$html` block predicate in `iwe_query` selects HTML blocks; their text is the HTML source

### Changed
- `iwe_query` `$text` and `$matches` block predicates ignore HTML comments in the block text

### Fixed
- HTML comment lines (`<!-- note -->`) are kept when write tools rewrite a document (previously dropped)
- HTML blocks such as `<div>`, `<details>` and `<script>` are kept as written when write tools rewrite a document (previously dropped)

## [0.31.0](https://github.com/iwe-org/iwe/compare/iwec-v0.30.0...iwec-v0.31.0) - 2026-11-05

### Fixed
- Usage and error messages on Windows now show the command as `iwec` (was `iwec.exe`)
- `iwe_query` update block operators treat a `$section` as one target, so `expect: 1` passes and inserted content lands once below the section (previously applied to every block in the section when it was not the first block under its parent)
- `iwe_inline` no longer pastes the inlined document's frontmatter into the body as a `---` block, so the host keeps its own frontmatter
- `dry_run` previews of `iwe_query`, `iwe_delete`, `iwe_rename`, `iwe_extract`, `iwe_inline` and `iwe_attach` reject schema violations like the real call (previously the preview skipped schema validation and reported success)

## [0.30.0](https://github.com/iwe-org/iwe/compare/iwec-v0.29.3...iwec-v0.30.0) - 2026-11-02

### Added
- `--instructions <TEXT>` and `--instructions-file <PATH>` flags to add workspace-specific instructions, so an agent connected to several servers knows what each workspace is for
- `--workspace` flag to serve a workspace other than the current directory

## [0.29.3](https://github.com/iwe-org/iwe/compare/iwec-v0.29.2...iwec-v0.29.3) - 2026-10-28

### Fixed
- `iwe_tree` and the `iwe://tree` resource now list documents that have no heading, and are much faster on workspaces with many nested documents

## [0.29.2](https://github.com/iwe-org/iwe/compare/iwec-v0.29.1...iwec-v0.29.2) - 2026-10-28

### Changed
- Read tools no longer wait for each other; only writes run exclusively

### Fixed
- Changes picked up by the file watcher could briefly replace a newer write to the same document, or drop a document that was deleted and recreated
- A failed file write no longer leaves the server's graph showing changes that never reached disk

## [0.29.1](https://github.com/iwe-org/iwe/compare/iwec-v0.29.0...iwec-v0.29.1) - 2026-10-24

### Fixed
- `iwe_rename` keeps `#section` anchors in wiki links such as `[[note#section]]` (previously these links were left pointing at the old name)

## [0.29.0](https://github.com/iwe-org/iwe/compare/iwec-v0.28.0...iwec-v0.29.0) - 2026-10-20

Workspace version bump — no user-visible changes in this crate.

## [0.28.0](https://github.com/iwe-org/iwe/compare/iwec-v0.27.0...iwec-v0.28.0) - 2026-10-17

### Added

- `iwe_query` accepts `sort: { field: { order, collation } }` with `binary` for codepoint order or a locale tag such as `sv-SE`

### Changed

- `iwe_find` and `iwe_query` `sort` on text fields use locale-aware collation: case and accents no longer split results, `Note 2` sorts before `Note 10` and emoji are ignored except to break ties (previously byte order)
- The collation language comes from `workspace.locale` in `.iwe/config.toml`, falling back to the system locale and then English

## [0.27.0](https://github.com/iwe-org/iwe/compare/iwec-v0.26.1...iwec-v0.27.0) - 2026-10-16

### Changed

- `iwe_rename` keeps `[[Name]]` links as they are when a note moves to another folder under the same file name, and otherwise writes the shortest name that resolves (previously every link was rewritten to the full path)
- `iwe_rename` rewrites a `[[Name]]` link to another note that would otherwise start pointing at the renamed note, so it keeps its target

## [0.26.1](https://github.com/iwe-org/iwe/compare/iwec-v0.26.0...iwec-v0.26.1) - 2026-10-08

### Fixed

- `iwe_query` no longer hangs when a query reaches a link to a missing document or to a non-markdown file

## [0.26.0](https://github.com/iwe-org/iwe/compare/iwec-v0.25.0...iwec-v0.26.0) - 2026-10-07

### Fixed

- Every tool that writes a document keeps a link to a directory as written (`[docs](docs/)` no longer becomes `[docs](docs.md)`) and keeps code spans and emphasis inside link text instead of flattening them to plain words.

## [0.25.0](https://github.com/iwe-org/iwe/compare/iwec-v0.24.2...iwec-v0.25.0) - 2026-10-02

### Changed

- The `iwe://config` resource reports the document collection under a `workspace` object (was `library`).
- The `[library]` configuration table is now `[workspace]`. A config that still says `[library]` keeps working.

### Fixed

- `iwe_retrieve` and the `review` / `refactor` prompts reject an unknown key with a `Document '<key>' not found` error instead of returning an empty placeholder document; `keys` used as the candidate set for `search` / `fuzzy` still match nothing.
- `iwe_tree` rejects unknown `keys` instead of silently leaving them out of the result.

### Deprecated

- The `iwe://config` resource still carries a `library` object, a copy of `workspace`, for clients that read the old name.

## [0.24.2](https://github.com/iwe-org/iwe/compare/iwec-v0.24.1...iwec-v0.24.2) - 2026-09-20

### Fixed

- The server no longer crashes when the workspace holds a flat document — a note with a few hundred headings, paragraphs or list items in a row and no nesting used to abort it during load.

## [0.24.1](https://github.com/iwe-org/iwe/compare/iwec-v0.24.0...iwec-v0.24.1) - 2026-09-16

### Fixed

- Writing a document leaves the file alone when the content is unchanged, instead of rewriting it and moving its modification time.
- `iwe_create` and `iwe_rename` reject a key with a `..` segment or a leading `/` before touching the graph. Such a key used to create, overwrite or delete a file outside the workspace.
- A write that fails on disk is reported as an error by every mutating tool. Previously the tool reported success and left the graph and the files out of step.

## [0.24.0](https://github.com/iwe-org/iwe/compare/iwec-v0.23.2...iwec-v0.24.0) - 2026-09-08

### Added

- `iwe_query` accepts `$startsWith` on `$key` — `{ $key: { $startsWith: notes/ } }` selects documents by key prefix.

## [0.23.2](https://github.com/iwe-org/iwe/compare/iwec-v0.23.1...iwec-v0.23.2) - 2026-09-08

Workspace version bump — no user-visible changes in this crate.

## [0.23.1](https://github.com/iwe-org/iwe/compare/iwec-v0.23.0...iwec-v0.23.1) - 2026-09-06

Workspace version bump — no user-visible changes in this crate.

## [0.23.0](https://github.com/iwe-org/iwe/compare/iwec-v0.22.0...iwec-v0.23.0) - 2026-08-30

Workspace version bump — no user-visible changes in this crate.

## [0.22.0](https://github.com/iwe-org/iwe/compare/iwec-v0.21.0...iwec-v0.22.0) - 2026-08-29

### Changed
- `query` results include frontmatter fields starting with `_`, `#`, `@` or `$` (previously omitted)

## [0.21.0](https://github.com/iwe-org/iwe/compare/iwec-v0.20.1...iwec-v0.21.0) - 2026-08-29

Workspace version bump — no user-visible changes in this crate.

## [0.20.1](https://github.com/iwe-org/iwe/compare/iwec-v0.20.0...iwec-v0.20.1) - 2026-08-24

### Changed
- MCP protocol support now spans revisions `2024-11-05` through `2026-07-28` (was capped at `2025-06-18`), including the `server/discover` method

### Fixed
- An `initialize` request without a `protocolVersion` receives a JSON-RPC error response (previously the server exited without answering)
- Version negotiation no longer echoes back an unknown protocol version; the server answers with a revision it supports

## [0.20.0](https://github.com/iwe-org/iwe/compare/iwec-v0.19.1...iwec-v0.20.0) - 2026-08-23

### Fixed
- Schemas are read from the project root, so `iwe_create` and `iwe_update` validate against `.iwe/schemas/` next to `.iwe/config.toml` (previously the server looked under the library directory and every write failed with a schema-not-found error whenever `library.path` was set)

## [0.19.1](https://github.com/iwe-org/iwe/compare/iwec-v0.19.0...iwec-v0.19.1) - 2026-08-14

Workspace version bump — no user-visible changes in this crate.

## [0.19.0](https://github.com/iwe-org/iwe/compare/iwec-v0.18.1...iwec-v0.19.0) - 2026-08-07

### Added
- Schema bindings honor `!`-negated `match` patterns in `.iwe/config.toml`, so a document a negated pattern unbinds is no longer validated on write.

## [0.18.1](https://github.com/iwe-org/iwe/compare/iwec-v0.18.0...iwec-v0.18.1) - 2026-08-02

### Fixed
- `iwe_rename` and `iwe_delete` now update links inside table cells, which used to silently keep pointing at the old document.
- Links to a hub document in a parent directory keep their target when a document is rewritten — a link from `a/b` to `a` stays `../a` (previously it was emptied).

## [0.18.0](https://github.com/iwe-org/iwe/compare/iwec-v0.17.0...iwec-v0.18.0) - 2026-08-01

### Fixed
- The search index behind mutation warnings no longer grows with every edit, so memory and search speed stay steady across a long session.

## [0.17.0](https://github.com/iwe-org/iwe/compare/iwec-v0.16.0...iwec-v0.17.0) - 2026-07-28

### Changed
- `iwe_create` now takes the complete document: `content` carries the frontmatter block and the title heading and is written verbatim, `key` is required, and `if_exists: "skip"` makes creation idempotent (was `title` plus a body, with the heading and the key generated for you).

### Fixed
- `iwe_create` no longer overwrites a file that exists on disk but has not reached the in-memory graph yet — the existence check now looks at the file as well, so `if_exists` decides in both cases.

## [0.16.0](https://github.com/iwe-org/iwe/compare/iwec-v0.15.0...iwec-v0.16.0) - 2026-07-26

### Fixed
- Server `instructions` string now lists `iwe_query` among the available tools (previously omitted).
- File watching now detects changes reliably when the project path resolves through a symlink (for example a macOS temp directory), where events were previously dropped and the in-memory graph went stale.

## [0.15.0](https://github.com/iwe-org/iwe/compare/iwec-v0.14.0...iwec-v0.15.0) - 2026-07-22

Workspace version bump — no user-visible changes in this crate.

## [0.14.0](https://github.com/iwe-org/iwe/compare/iwec-v0.13.0...iwec-v0.14.0) - 2026-07-21

### Changed
- `iwe_squash` keeps the document's YAML frontmatter in its output (previously dropped).

### Fixed
- Reading a document with an indented HTML block no longer crashes the server.

## [0.13.0](https://github.com/iwe-org/iwe/compare/iwec-v0.12.0...iwec-v0.13.0) - 2026-07-15

### Added
- `iwe_query` relational operators gain a `$size` count predicate — `$includedBy: { $size: 0 }` (roots), `$includes: { $size: 0 }` (leaves), `$referencedBy: { $size: { $gte: 5 } }` (hubs). Takes a non-negative integer or a mapping of `$eq` / `$ne` / `$gt` / `$gte` / `$lt` / `$lte` comparisons.

### Changed
- `iwe_query` relational operators default to direct edges when `maxDepth` / `maxDistance` is omitted; an unbounded walk is now spelled `maxDepth: 0` / `maxDistance: 0` (was unbounded by default). `match` is now optional, defaulting to any document.

## [0.12.0](https://github.com/iwe-org/iwe/compare/iwec-v0.11.0...iwec-v0.12.0) - 2026-07-12

### Added
- `iwe_create`, `iwe_update`, and `iwe_query` (`update` / `delete`) now return non-blocking stats warnings alongside a successful result — orphan pages, dangling links, and (on create/update) near-identical pages — as `warning:` content blocks, each finding reported once per session. They never block a write; schema validation remains the only hard reject.
- `iwe_stats` with a `key` now returns a `similarPages` array of documents near-identical to that page.

### Changed
- Markdown link text in rendered document content is kept as written by default; set the `refs_text` markdown option to `normalize` to rewrite each link's text to the linked document's title as before.
- Mutating tools (`iwe_create`, `iwe_update`, `iwe_delete`, `iwe_query`, `iwe_rename`, `iwe_extract`, `iwe_inline`, `iwe_attach`) now reject a change that would leave a touched document violating its bound schema, returning a detailed error carrying the readable report and a structured `violations` payload; nothing is written and the in-memory graph is left untouched. `iwe_normalize` and `iwe_squash` are unaffected.

## [0.11.0](https://github.com/iwe-org/iwe/compare/iwec-v0.10.0...iwec-v0.11.0) - 2026-07-10

### Added
- `iwe_create` gains an optional `key` parameter — create a document at an explicit key instead of a title-derived slug. Derive it from stable metadata (entity name, session date); subdirectory keys (e.g. `people/ada`) are allowed; omit the file extension. Creation fails if a document with that key already exists.
- `iwe_query` `find` operations accept a `search` clause (`search: { lexical, fuzzy }`) — relevance selection that restricts and orders results; a `lexical` query with no searchable terms returns an empty array plus a warning content block.
- `iwe_retrieve` gains `search` / `fuzzy` (seed queries), `expand` (object over `includes` / `includedBy` / `references` / `referencedBy` → integer depths, `0` = unbounded), and `max_documents` (cap the documents returned after expansion). With a search query the tool finds seed documents within the candidate set (`keys` + selector) and expands the graph around the ordered seeds.

### Changed
- `iwe_retrieve` `limit` now caps the seed documents before expansion (top-N by relevance when searching, the first N of the selection otherwise); use `max_documents` for the post-expansion document cap.
- `iwe_retrieve` no longer expands by default — omit `expand` and it returns the requested document(s) only (previously the implicit behavior was one level of children and parents).
- `iwe_delete` and `iwe_query` deletes now also remove any parent directory left empty by a removed document, matching the CLI (previously empty directories were kept).

### Deprecated
- `iwe_retrieve` `depth` / `context` / `links` — retained as aliases for `expand`'s `includes` / `includedBy` / `references`; passing `expand` together with any of them is an error.

## [0.10.0](https://github.com/iwe-org/iwe/compare/iwec-v0.9.0...iwec-v0.10.0) - 2026-07-09

Workspace version bump — no user-visible changes in this crate.

## [0.9.0](https://github.com/iwe-org/iwe/compare/iwec-v0.8.0...iwec-v0.9.0) - 2026-07-09

### Added
- `iwe_query` tool runs an IWE query/block-selection operation document — `operation` is `find` / `count` / `update` / `delete` and `document` is the operation as a YAML string. It exposes the `$content` membership filter, the `$content` / `$blocks` / `$matches` projection sources, and the block update operators (`$replace`, `$replaceText`, `$insertBefore`, `$insertAfter`, `$append`, `$delete`). `find` and `count` read; `update` applies frontmatter and block edits; `delete` removes documents with reference cleanup. The tool is always strict: every mutating application must carry an `expect` guard or the operation is refused with the missing guards named. `update` / `delete` accept `dry_run` to preview without writing.

## [0.8.0](https://github.com/iwe-org/iwe/compare/iwec-v0.7.0...iwec-v0.8.0) - 2026-07-07

### Changed
- `iwe_find` replaces its `query` parameter with explicit `fuzzy` (match on document title and key) and `lexical` (BM25 full-text over title and body) parameters; supplying both fuses the results with Reciprocal Rank Fusion. Set the stemming language for lexical search with `[search] language` in the configuration.

## [0.7.0](https://github.com/iwe-org/iwe/compare/iwec-v0.6.1...iwec-v0.7.0) - 2026-07-03

### Added
- `iwe_retrieve` and `iwe_find` accept `max_tokens` / `max_document_tokens` (and `iwe_retrieve` a `limit`) to bound output; all are unlimited unless set. When a limit trims the output, the tool appends a second content block with a JSON truncation summary (`truncated`, `emitted`, `matched`, `clipped`, `tokens`, `budget`, `hint`) alongside the unchanged primary JSON.

### Removed
- `iwe_retrieve` tool `no_content` parameter — removed; the tool always returns content.

## [0.6.1](https://github.com/iwe-org/iwe/compare/iwec-v0.6.0...iwec-v0.6.1) - 2026-07-03

### Fixed
- `iwe_normalize` now actually reformats documents on disk: it compares each document's normalized form against the file's current contents and rewrites the ones that differ, reporting an accurate `normalized` count instead of always returning `0`.
- `iwe_create` rejects a title with no alphanumeric characters (e.g. `"!!!"`) instead of writing an empty-named file.
- `iwe_attach` and the `iwe://config` resource return an error instead of crashing the server when an attach action's template is malformed.
- The file watcher maps a file named `note.md.md` to the key `note.md` instead of `note`, matching how the graph loads documents from disk.
- Repeatedly saving a watched document that contains a table no longer leaks memory as the server re-parses it.

## [0.6.0](https://github.com/iwe-org/iwe/compare/iwec-v0.5.0...iwec-v0.6.0) - 2026-06-27

Workspace version bump — no user-visible changes in this crate.

## [0.5.0](https://github.com/iwe-org/iwe/compare/iwec-v0.4.0...iwec-v0.5.0) - 2026-06-23

### Added
- `--host` flag sets the address the HTTP transport binds to (default `127.0.0.1`); pass `--host 0.0.0.0` to accept connections from other machines.
- `format = "djot"` in the configuration makes the server read, write, and watch [djot](https://djot.net/) `.dj` documents (default remains `markdown` with `.md`).

### Fixed
- The server no longer leaks memory while watching a folder; repeatedly saving documents used to grow memory without bound and could exhaust RAM and swap over a long session.

## [0.4.0](https://github.com/iwe-org/iwe/compare/iwec-v0.3.2...iwec-v0.4.0) - 2026-06-22

### Added

- `--transport` flag selects how the server is served: `stdio` (default, unchanged) or `http`. With `--transport http` the server listens for Streamable HTTP connections at `http://127.0.0.1:<port>/mcp`, with `--port` setting the port (default `8000`). The server speaks plain HTTP and binds to localhost only; put a reverse proxy in front of it for TLS or remote access.

## [0.3.2](https://github.com/iwe-org/iwe/compare/iwec-v0.3.1...iwec-v0.3.2) - 2026-06-05

Workspace version bump — no user-visible changes in this crate.

## [0.3.1](https://github.com/iwe-org/iwe/compare/iwec-v0.3.0...iwec-v0.3.1) - 2026-06-03

Workspace version bump — no user-visible changes in this crate.

## [0.3.0](https://github.com/iwe-org/iwe/compare/iwec-v0.2.0...iwec-v0.3.0) - 2026-06-02

### Changed

- The `iwe_normalize` tool now recognizes task-list markers in list items (`- [ ]`, `- [x]`) and normalizes `[X]` to lowercase `[x]`
- List items are now a distinct node type rather than sections, so `iwe_stats` no longer counts them toward the section total and `iwe_extract` no longer lists them as extractable sections (block numbers shift accordingly)

## [0.2.0](https://github.com/iwe-org/iwe/compare/iwec-v0.1.10...iwec-v0.2.0) - 2026-06-02

Workspace version bump — no user-visible changes in this crate.

## [0.1.10](https://github.com/iwe-org/iwe/compare/iwec-v0.1.9...iwec-v0.1.10) - 2026-05-30

### Fixed

- File-watcher document keys join relative path components with `/` so they use forward-slash separators on all platforms (previously preserved Windows backslashes)

## [0.1.9](https://github.com/iwe-org/iwe/compare/iwec-v0.1.8...iwec-v0.1.9) - 2026-05-27

Workspace version bump — no user-visible changes in this crate.

## [0.1.8](https://github.com/iwe-org/iwe/compare/iwec-v0.1.7...iwec-v0.1.8) - 2026-05-23

Workspace version bump — no user-visible changes in this crate.

## [0.1.7](https://github.com/iwe-org/iwe/compare/iwec-v0.1.6...iwec-v0.1.7) - 2026-05-20

Workspace version bump — no user-visible changes in this crate.

## [0.1.6](https://github.com/iwe-org/iwe/compare/iwec-v0.1.5...iwec-v0.1.6) - 2026-05-17

Workspace version bump — no user-visible changes in this crate.

## [0.1.5](https://github.com/iwe-org/iwe/compare/iwec-v0.1.4...iwec-v0.1.5) - 2026-05-16

Workspace version bump — no user-visible changes in this crate.

## [0.1.4](https://github.com/iwe-org/iwe/compare/iwec-v0.1.3...iwec-v0.1.4) - 2026-05-15

Workspace version bump — no user-visible changes in this crate.

## [0.1.3](https://github.com/iwe-org/iwe/compare/iwec-v0.1.2...iwec-v0.1.3) - 2026-05-05

Workspace version bump — no user-visible changes in this crate.

## [0.1.2](https://github.com/iwe-org/iwe/compare/iwec-v0.1.1...iwec-v0.1.2) - 2026-05-04

### Changed

- Filter expressions in `iwe_find` / `iwe_update` / `iwe_delete` accept the natural form `{type: tracker, $or: [...]}` — bare field keys may be mixed with `$and`/`$or`/`$nor`/`$key`/graph operators at document-matching positions, combining via implicit AND (previously rejected).

### Removed

- Top-level `$not` in MCP query filters. `$not` is now field-level only (matching MongoDB); use `$nor: [filter]` for document-level negation. Top-level `$not` returns a parse-time error pointing to `$nor`.

## [0.1.1](https://github.com/iwe-org/iwe/compare/iwec-v0.1.0...iwec-v0.1.1) - 2026-05-03

Workspace version bump — no user-visible changes in this crate.

## [0.1.0](https://github.com/iwe-org/iwe/compare/iwec-v0.0.70...iwec-v0.1.0) - 2026-05-01

### Added

- `iwe_retrieve` accepts `children: bool` to populate the `includes` array independently of `no_content`

### Changed

- `find`, `retrieve`, `stats`, and prompt assembly rewired onto the new query engine; tests updated for the new wire format
- `iwe_find` returns a bare array of result objects (the `{query, limit, total, results}` envelope is removed); each result flattens user frontmatter alongside `key`, `title`, `includedBy`
- `iwe_retrieve` returns a bare array of document objects (the `{documents}` envelope is removed); `includes` entries carry `sectionPath`
- `iwe_retrieve` `no_content` no longer implies child population; pass `children: true` for that
- `iwe_tree` always emits `children: []` for leaf nodes
- `review` and `refactor` prompts embed the new array-shaped retrieve JSON

## [0.0.70](https://github.com/iwe-org/iwe/compare/iwec-v0.0.69...iwec-v0.0.70) - 2026-04-25

### Added

- Add --in structural set selector across read commands ([#269](https://github.com/iwe-org/iwe/pull/269))
- Add time format in addition to date format ([#268](https://github.com/iwe-org/iwe/pull/268))

### Other

- Update readme

## [0.0.68](https://github.com/iwe-org/iwe/compare/iwec-v0.0.67...iwec-v0.0.68) - 2026-04-22

### Fixed

- Index links inside the tables ([#255](https://github.com/iwe-org/iwe/pull/255))
