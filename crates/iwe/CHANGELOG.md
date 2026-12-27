# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.41.1](https://github.com/iwe-org/iwe/compare/iwe-v0.41.0...iwe-v0.41.1) - 2026-12-27

### Fixed
- `find` and `retrieve` edge lists (`includes`, `includedBy`, `referencedBy`) name every section that links to a document, in a stable order, so the same `key` can appear more than once (previously only one section was listed, and which one could change between runs)

## [0.41.0](https://github.com/iwe-org/iwe/compare/iwe-v0.40.0...iwe-v0.41.0) - 2026-12-24

### Changed
- `$includedBy`, `$includes`, `$references` and `$referencedBy` filters skip only the document itself, so a document that matches `match` is still found when another matching document reaches it, and `$includedBy: { match: {} }` selects every document with a parent (previously every document matching `match` was dropped from the result)

### Fixed
- `iwe init` in an empty folder says no notes were found and suggests `iwe new` (previously it printed "0 files here" and hints for commands with nothing to work on)
- `iwe init` no longer suggests `iwe normalize --dry-run`, which does not exist
- `update` and `normalize` help no longer claim that `_` and `@` fields are protected or that link titles are updated by default
- `update -c` with `--filter` fails with an error (previously the filter was ignored and the document was overwritten)
- `delete --filter` that matches nothing prints `No documents matched` and honors `--expect 0` (previously it failed with "provide a KEY or --filter")
- `extract` without `--action` uses the extract action whose name sorts first (previously the choice was random when several were configured)
- `create --set` rejects field names starting with `$`, as `update --set` does (previously they were written to the frontmatter)
- `attach` formats `{{today}}` and `{{now}}` with the configured date format, time format and locale (previously keys always used `%Y-%m-%d` and `{{now}}` matched `{{today}}`)
- `attach --list` prints actions sorted by name (previously in random order)

### Deprecated
- `--roots` — use `--filter '$includedBy: { $size: 0 }'`; it still works and prints a warning

## [0.40.0](https://github.com/iwe-org/iwe/compare/iwe-v0.39.1...iwe-v0.40.0) - 2026-12-20

### Changed
- Commands use less memory: the graph no longer keeps a copy of every note's text, and the search index stores term counts instead of every word
- Similar-page scores can differ in the last digits from floating-point rounding

### Fixed
- `stats` checks `#anchor` links against the heading ids GitHub generates (previously valid anchors for headings with dots, underscores, apostrophes or repeated titles were reported as broken, and some invalid ones were accepted)
- `stats` checks same-note markdown links like `[text](#anchor)` for broken anchors (previously only `[[#anchor]]` was checked)

## [0.39.1](https://github.com/iwe-org/iwe/compare/iwe-v0.39.0...iwe-v0.39.1) - 2026-12-15

### Changed
- A list item that starts with another list, like `- - item`, keeps the nesting (previously the two lists were merged into one)

### Fixed
- `normalize` keeps an ordered list that does not start at 1 as a list when it follows text inside a list item (previously a second run joined it into the text)
- `normalize`, `rename` and other writes keep list items that start with a nested list, quote, table or heading as they are (previously list numbers, formatting, link URLs, table alignment and heading markers were lost)
- Links inside a quote or table at the start of a list item are counted by `stats` and updated by `rename`

## [0.39.0](https://github.com/iwe-org/iwe/compare/iwe-v0.38.0...iwe-v0.39.0) - 2026-12-13

### Added
- `table_padding` formatting option: set it to `false` in `[markdown.formatting]` to write table cells without padding them to the column width

### Changed
- Building from source now requires Rust 1.100 (previously 1.82)

### Fixed
- `normalize` adds a backslash only where a character would otherwise change the meaning (previously underscores in names like `file_<name>_v2`, blanks like `____`, spaced asterisks and a number such as `7.` at the start of a wrapped line were escaped)

## [0.38.0](https://github.com/iwe-org/iwe/compare/iwe-v0.37.0...iwe-v0.38.0) - 2026-12-06

### Added
- `normalize_header_levels` option in `[markdown.formatting]` that rewrites heading levels from the document structure, so top-level headings become `#` and skipped levels are closed up
- `stats` lists links whose `#anchor` matches no heading in the target note in a new Broken Anchors section (previously only links to missing notes were reported)
- `extract --new-key <KEY>` to choose the key of the extracted document, so `--dry-run` shows the key the real run will use
- `-k/--key` on `extract` and `inline` as an alternative to the positional document key

### Changed
- `normalize` keeps heading levels as written, including documents that start at `##` and skipped levels (previously every document was re-leveled to start at `#` with no gaps)
- Headings nest under the nearest heading above them with a lower level (previously a heading at or above the level of the first heading in a section was treated as its sibling)
- `normalize` keeps hard line breaks by default and writes them as a trailing `\` unless `line_break_style = "spaces"` is set; set `preserve_line_breaks = false` to join the lines as before (previously hard breaks were replaced with a space)
- `init` no longer writes `preserve_line_breaks` into the config and only detects whether hard breaks use trailing spaces

### Fixed
- `update` places inserted headings at the level of the section they go under or next to, and deleting a heading keeps the headings below it at its level (previously heading levels were recomputed from the nesting depth)
- `update` block edits keep footnote references as `[^label]` (previously written as escaped text `\[^label]`)
- `update --replace-text` keeps the rest of the block as written: djot syntax, inline comments and escaped characters at the start of a paragraph (previously the block could be rewritten in markdown syntax, lose comments or change kind)
- `update --replace-text` rejects a result that is no longer a single block of the same kind (previously everything after the first block was dropped)
- `update` block payloads that define a footnote label the page already defines are rejected (previously the page ended up with two definitions)
- `update` block payloads that carry frontmatter are rejected (previously the frontmatter was dropped)
- `delete` turns plain `[[key]]` links to the deleted document into the key text (previously the link was removed together with its text)
- `extract` works on top-level headings, placing the link at the top of the document (previously it failed with "Cannot extract top-level document section")
- `docs agent` tells agents to always pass `--limit` to `find`, since omitting it returns every match (previously it claimed a default result limit of 20)

## [0.37.0](https://github.com/iwe-org/iwe/compare/iwe-v0.36.1...iwe-v0.37.0) - 2026-12-01

### Added
- `footnote` block kind in `$blocks` and the `$footnote` operator in queries

### Changed
- A footnote definition of several words is read as a footnote (previously a plain paragraph), so `normalize` reformats its continuation lines and a four-space-indented block right after it becomes part of the footnote
- Document schemas ignore footnote definitions, the way they ignore HTML blocks and comments

### Fixed
- Code block language is written right after the fence, e.g. ```` ```lang ```` (previously ```` ``` lang ````), so renderers that don't trim the info string detect the language again
- `create --content` help no longer claims the document is written verbatim; the body is normalized
- `iwe normalize` leaves a paragraph that starts with a `*` glued to a word unchanged on repeated runs (previously it switched between `\*` and `*` every time)
- Footnotes are kept on `normalize` and `update`: a one-word footnote definition is no longer turned into a link and lost, and `[^label]` stays a footnote reference
- `extract`, `inline` and `squash` keep footnotes working: definitions follow the text that references them, and clashing labels are renamed

## [0.36.1](https://github.com/iwe-org/iwe/compare/iwe-v0.36.0...iwe-v0.36.1) - 2026-11-29

### Changed
- Symlinked notes are no longer loaded and notes can't be written through a symlinked file or folder (previously a symlink could read or overwrite files outside the workspace)
- `new` fails when the key's file is a symlink or sits in a symlinked folder, whatever `--if-exists` says (previously it reported the note as existing, skipped it or added a suffix)

## [0.36.0](https://github.com/iwe-org/iwe/compare/iwe-v0.35.1...iwe-v0.36.0) - 2026-11-27

### Changed
- Links to notes with a letter after the last dot in the name (like `notes.draft`) are written with `.md` when `refs_extension` is empty (previously without an extension, so IWE could not read them back)

### Fixed
- `iwe rename` updates links to notes with a letter after the last dot in the name when `refs_extension` is set (previously the links were not found and were left broken)
- `iwe rename` updates wiki links to notes with a dot in the name, like `[[notes.draft]]` (previously they were not found)
- Links to a note whose own name ends in `.md` resolve to that note (previously they pointed at the note without the `.md`)

## [0.35.1](https://github.com/iwe-org/iwe/compare/iwe-v0.35.0...iwe-v0.35.1) - 2026-11-24

### Fixed
- A config file from an older version that can't be updated (read-only, or owned by another user) is now used as-is with a warning (previously every command failed)

## [0.35.0](https://github.com/iwe-org/iwe/compare/iwe-v0.34.0...iwe-v0.35.0) - 2026-11-21

### Changed
- Djot documents follow the `increment_ordered_list_bullets` setting for ordered lists (previously items were always numbered in sequence)

### Fixed
- `find --lexical` finds a single Chinese, Japanese or Korean character inside longer text (previously only a character standing on its own was found)
- Code blocks keep blank lines at their start and end (previously they were dropped whenever a document was written)
- A code block whose info string contains a backtick is written with a `~~~` fence (previously it got a backtick fence that is not valid markdown, and `normalize` then turned the block into plain text)
- Ordered lists keep their start number, so a list starting at `3.` stays at `3.` (previously it was renumbered from `1.`)
- `create`, `update --content`, `update` block content and `normalize -k` read djot in a djot workspace (previously the content was read as markdown, so `*strong*` became `_emphasis_`)
- Keys that keep a document extension, such as `page.md` for a file named `page.md.md`, select that document in `find`, `delete`, `retrieve`, `update`, `rename`, `attach`, `normalize`, `$key` in `--filter` and other places that take a key (previously the extension was stripped again and the command acted on `page`)
- `retrieve --exclude` removes edges to exactly the excluded document when keys keep a document extension, such as `page.md` for a file named `page.md.md` (previously edges to `page` and `page.md` were confused)
- `create` and `new` with `--if-exists fail`, `skip` or `suffix` no longer overwrite a document that another process writes between the existence check and the write
- `attach` refuses to overwrite a target file that exists but is not indexed, for example an ignored one (previously it replaced the file's content)
- `update` with a block operation that matches nothing, or `--set` to the value a field already has, leaves the document untouched (previously it could rewrite the file with formatting changes)
- Memory session start no longer repeats a document whose key keeps a document extension in later sections (previously it could be listed twice)

## [0.34.0](https://github.com/iwe-org/iwe/compare/iwe-v0.33.0...iwe-v0.34.0) - 2026-11-19

### Added
- `session_start.max_tokens` memory policy setting caps the whole session-start block, policy text included, by dropping listed entries from the end
- `session_start.exclude` memory policy setting takes a filter for documents session start never lists, such as retired ones

### Changed
- `retrieve` output includes each document's frontmatter — a `frontmatter` object in JSON and YAML, nested under `frontmatter:` in the markdown header — and `--frontmatter false` leaves it out (previously frontmatter was never shown)
- `internal claude session inbox` without a session id prints each candidate's evidence under its summary (previously only the first line of the body was shown)
- `retrieve --exclude` also removes the excluded keys from the `includes`, `includedBy`, `references` and `referencedBy` lists (previously they were still listed there with their titles)
- `internal claude session stage` refuses a proposal whose evidence has no double-quoted text, or quotes text that does not appear in the session transcript (previously any non-empty evidence was accepted)
- `internal claude session complete` counts a staged candidate as offered when it settles as written or rejected, and `--offered` is only for offers that were never staged (previously distill passed the staged count, so running `complete` again counted the same offers twice)
- Memory reflect and init texts pass `--strict` on every `create`, `update` and `delete` they suggest (previously only distill did)
- Memory distill, init and query cookbook texts describe user selection as a rule distill follows rather than a guarantee, since other writers can still change the store (previously they said nothing reaches memory unselected)
- `internal claude session complete --drop-pending` marks leftover proposals as `dropped` and keeps them out of the rejection list that distill and reflect learn from (previously they were recorded as rejected by the user)
- `internal claude session adopt` records the adopted line range in the session record, and `session list` shows a session as `adopted` when its unread tail was adopted after a partial read (previously it showed as distilled)

### Fixed
- `find --lexical` matches different forms of a word in Russian, Greek, Arabic and Tamil, and in more cases for accented languages such as French, Portuguese and Turkish (previously stemming silently did nothing for non-Latin scripts)
- `find --lexical` finds words inside Chinese, Japanese and Korean text, and no longer matches unrelated Chinese characters that sound the same
- Memory session start still shows the policy's `At session start` section and the distill backlog when no document matches the listing (previously the whole block was dropped)
- Memory session start keeps each listing within its own `max_tokens` (previously the first entry was always kept, even over the limit)
- `internal claude session complete` checks an area hub against its schema before linking a written document into it, and warns instead of writing when the hub would fail (previously the hub was written without a check)
- `internal claude session complete` saves the session record before linking area hubs and records a repeated capture or rejection only once, so a failed run can be run again (previously a failure could leave hubs linked with no record, and a repeated run counted twice)
- A write that fails part way through restores the files it already changed (previously the earlier changes stayed on disk)
- `update -k <key> --content` checks `--expect` against the document (previously the flag was silently ignored in body-overwrite mode)

## [0.33.0](https://github.com/iwe-org/iwe/compare/iwe-v0.32.0...iwe-v0.33.0) - 2026-11-11

### Changed
- `normalize` without `-k` fails outside an IWE project instead of rewriting every markdown file under the current directory with the default settings (`normalize -k` still works anywhere)

### Fixed
- `init --okf` schema accepts datetimes such as `2026-09-23T00:00:00Z` in `stale_after`, `sources[].last_modified` and `usage_window`, as the OKF spec requires (previously only plain dates passed)
- `delete` with several matched documents now removes every link to them; previously only the links to the last one were cleaned up when they shared a parent
- `inline` of a document into itself fails with an error instead of crashing
- `find`, `update` and `delete` filters with an empty mapping such as `status: {}` match only documents whose field is an empty mapping (previously they matched every document)
- `delete` no longer treats a fragment-only link such as `[Intro](#intro)` in a child document as a link to the parent document
- Links with a percent-encoded `#` in the path (`%23`) resolve to the right document
- `normalize` no longer turns escaped characters into markup, such as `\#` or `\>` in a list item becoming a heading or quote, or `\[[x]]` becoming a wiki link
- `normalize` writes a lone `*` in a paragraph that also has emphasis as `\*`, so existing documents may change once on the next run
- `normalize` keeps indentation inside a code block that starts a list item
- `normalize` keeps two-space line breaks inside block quotes
- `update` with `$insertAfter` on an empty `$section` inserts after the section instead of nesting the new block inside it
- `normalize` of djot documents keeps an escaped `<` literal
- `update` with `$delete` of every item in a list no longer leaves an extra blank line
- `normalize` keeps frontmatter that is not valid YAML as written instead of replacing it with `{}`, and `update --set` or `--unset` on such a document fails instead of dropping the old fields
- `normalize` no longer treats a `---` block in the middle of a document as frontmatter, which replaced the real frontmatter and dropped the text between the dashes
- `rename` and `extract` keep the original document when the new file cannot be created (previously the original was already deleted)
- `rename` to a name that differs only in letter case from another document fails instead of overwriting that document on case-insensitive file systems
- `new --key`, `rename` and `extract` reject keys with an empty segment or a segment starting with `.`, such as `dir/` or `.`, which created hidden files that disappeared from the workspace
- `rename` and `extract` fail instead of overwriting a file that exists on disk but is not part of the loaded workspace
- `normalize` of djot documents keeps a code block that contains a backtick fence (previously it broke on the second run)
- `normalize` of djot documents keeps empty task items and the text of description list terms and table captions (previously dropped)
- `internal claude session` commands fail instead of replacing a session record they cannot read, so rejected proposals are not offered again
- An invalid date or time format in the config is reported as a config error instead of crashing `new` and `create --template`, and `init --date-format` rejects an invalid format
- `squash` stops at a link back to a document it is already expanding, so cyclic references finish quickly instead of repeating content
- `update` with `$replace` or `$insertAfter` on `$header` acts on each header instead of the whole section when every block under it also matches, so `$replace` no longer deletes the subsections
- `inline` that deletes the inlined document also removes the other links to it from the source document instead of leaving them dangling
- `normalize` keeps escaped `&amp;`-style entities, `\<https://...>`, `\![alt](...)` and `\[` before a link literal, and keeps non-breaking spaces instead of turning them into plain spaces
- `normalize` keeps two adjacent lists separate instead of merging them into one on the second run
- `normalize` of djot tables no longer adds a backslash before `|` inside code spans on every run
- `normalize` of djot documents keeps escaped list markers such as `\(1)` and escaped `\:::` literal, and keeps raw blocks such as `=latex` as raw blocks instead of turning them into code blocks
- `squash` keeps content in its original order and writes headings deeper than six levels as level six instead of plain text
- `update` and `delete` with `--dry-run` check the document-level `--expect` count and fail on a mismatch, like the real run and like block-level `expect`
- `export` with the default `--depth 0` follows links to every level, as documented, instead of exporting only the top documents without edges
- `export` DOT output escapes backslashes in titles, so a title ending in `\` no longer produces an invalid file
- `stats` markdown output shows the block and inline reference counts instead of empty lines
- `find --fuzzy` ignores letter case like `--lexical`, so a query with capitals such as `Project` matches `project plan` (previously it matched nothing)
- `normalize` keeps the title of external links and images instead of dropping it

## [0.32.0](https://github.com/iwe-org/iwe/compare/iwe-v0.31.0...iwe-v0.32.0) - 2026-11-07

### Added
- `$comment` block predicate matches blocks by their HTML comments (a comment line after the block, or an inline comment in its text); a string matches the whole comment text and `{}` matches any commented block
- `$html` block predicate selects HTML blocks; their text is the HTML source, and `$replaceText`, `$replace` and `$delete` work on them

### Changed
- `$text` and `$matches` block predicates ignore HTML comments in the block text

### Fixed
- HTML comment lines (`<!-- note -->`) after a paragraph, heading, list item or quote are kept by `normalize` and other commands (previously dropped)
- HTML blocks such as `<div>`, `<details>` and `<script>` are kept as written by `normalize` and other commands (previously dropped)
- Text written as `\<tag>` stays escaped instead of turning into a real HTML tag
- Raw HTML in djot documents is kept as raw HTML (previously turned into a code block or plain text)

## [0.31.0](https://github.com/iwe-org/iwe/compare/iwe-v0.30.0...iwe-v0.31.0) - 2026-11-05

### Fixed
- Wiki embeds (`![[image.png]]`, `![[image.png|300]]`) are kept as written when a document is re-rendered by `normalize`, `rename` and other commands (previously rewritten as Markdown images)
- Link and image destinations containing spaces are written as `<path with spaces>` so they stay valid Markdown
- `update --delete`, `--insert-after` and other block operators treat a `$section` as one target, so `expect: 1` passes and inserted content lands once below the section (previously applied to every block in the section when it was not the first block under its parent)
- Email autolinks (`<name@example.com>`) are kept as written by `normalize` and other commands (previously rewritten as a broken relative link `[name@example.com](name@example.com)`)
- `inline` keeps the host document's frontmatter and drops the inlined document's frontmatter (previously the inlined frontmatter was pasted into the body as a `---` block and a later `inline` took it over as the host's frontmatter)
- `update --strict --dry-run` and `delete --strict --dry-run` report schema violations and exit 2 like the real run (previously the preview skipped schema validation and reported success)
- `update -c --dry-run` reports `'<key>' unchanged` when the new content matches the document (previously reported `Would update`)

## [0.30.0](https://github.com/iwe-org/iwe/compare/iwe-v0.29.3...iwe-v0.30.0) - 2026-11-02

Workspace version bump — no user-visible changes in this crate.

## [0.29.3](https://github.com/iwe-org/iwe/compare/iwe-v0.29.2...iwe-v0.29.3) - 2026-10-28

### Fixed
- `tree` without filters now lists documents that have no heading, matching `tree --roots`, and is much faster on workspaces with many nested documents

## [0.29.2](https://github.com/iwe-org/iwe/compare/iwe-v0.29.1...iwe-v0.29.2) - 2026-10-28

### Added
- Static Linux builds (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`) attached to each GitHub release alongside the glibc builds

### Fixed
- Linux binaries installed with npm or Homebrew now run on any distribution, including older ones and Alpine (previously they required glibc 2.39 or newer)

## [0.29.1](https://github.com/iwe-org/iwe/compare/iwe-v0.29.0...iwe-v0.29.1) - 2026-10-24

### Fixed
- `rename` keeps `#section` anchors in wiki links such as `[[note#section]]` (previously these links were left pointing at the old name)
- Wiki links with a `#section` anchor now count as links to the note in `find`, `tree` and other commands

## [0.29.0](https://github.com/iwe-org/iwe/compare/iwe-v0.28.0...iwe-v0.29.0) - 2026-10-20

### Changed

- Lower memory use when loading large workspaces

### Fixed

- `iwe create`, `iwe normalize` and other document writes keep text that follows a code block, horizontal rule or heading inside a list item with no blank line between them (previously the text was dropped, or merged into the heading)

## [0.28.0](https://github.com/iwe-org/iwe/compare/iwe-v0.27.0...iwe-v0.28.0) - 2026-10-17

### Added

- `--sort field:DIR:COLLATION` and `sort: { field: { order, collation } }` in query documents, with `binary` for codepoint order or a locale tag such as `sv-SE`

### Changed

- `find --sort` and query `sort` on text fields use locale-aware collation: case and accents no longer split results, `Note 2` sorts before `Note 10` and emoji are ignored except to break ties (previously byte order)
- The collation language comes from `workspace.locale` in `.iwe/config.toml`, falling back to the system locale and then English

### Fixed

- `workspace.locale` and `markdown.locale` values with a `@` modifier such as `de_DE@euro` now format dates in that language (previously they fell back to POSIX)

## [0.27.0](https://github.com/iwe-org/iwe/compare/iwe-v0.26.1...iwe-v0.27.0) - 2026-10-16

### Changed

- `rename` keeps `[[Name]]` links as they are when a note moves to another folder under the same file name, and otherwise writes the shortest name that resolves (previously every link was rewritten to the full path)
- `rename` rewrites a `[[Name]]` link to another note that would otherwise start pointing at the renamed note, so it keeps its target

## [0.26.1](https://github.com/iwe-org/iwe/compare/iwe-v0.26.0...iwe-v0.26.1) - 2026-10-08

### Fixed

- `find` and `count` no longer crash or list non-documents when a document links to a missing document or to a non-markdown file; `--referenced-by` and `--included-by` only return existing documents

## [0.26.0](https://github.com/iwe-org/iwe/compare/iwe-v0.25.0...iwe-v0.26.0) - 2026-10-07

### Changed

- A markdown document edited with the editor tools in a Claude Code session is no longer rewritten into canonical form behind the edit; only writes through `iwe` normalize on the way in (previously the whole file was rewritten in place, which broke links and reformatted project markdown such as `README.md`). The schema check on such an edit is unchanged.

### Fixed

- `iwe normalize` and every other document write keep a link to a directory as written: `[docs](docs/)` no longer becomes `[docs](docs.md)`, and `[up](..)` no longer becomes `[up](...md)`, both of which pointed at a file that does not exist.
- Inline formatting inside link text survives a write: `` [`iwe` tool](setup.md) `` and `[the **setup** guide](setup.md)` keep their code spans and emphasis (previously the link text was flattened to plain words).

## [0.25.0](https://github.com/iwe-org/iwe/compare/iwe-v0.24.2...iwe-v0.25.0) - 2026-10-02

### Changed

- The `[library]` configuration table is now `[workspace]`. A config written for an earlier version is migrated in place the first time a command reads it — the table is renamed and the file's `version` becomes `4`. A config that still says `[library]` is read as before.
- `iwe init --workspace <DIR>` names the subdirectory holding the markdown files (was `--library`).
- `iwe init --json` reports the detected directory as `evidence.workspace_path` and keys its settings map with `workspace.path`, `workspace.date_format` and `workspace.frontmatter_document_title` (previously `library_path` and `library.*`).
- Help text, examples and shipped documentation now call the document collection a workspace.

### Fixed

- `tree -k` with a filter or anchor, `export -k`, and `update -k` in mutation mode now fail on an unknown key (previously the key was silently dropped, producing empty output or `No documents matched`).
- `retrieve` and every command above report all unknown keys in one error, `Documents not found: 'a', 'b'` (previously only the first).

### Deprecated

- `iwe init --library <DIR>` retained as a hidden alias for `--workspace`.

## [0.24.2](https://github.com/iwe-org/iwe/compare/iwe-v0.24.1...iwe-v0.24.2) - 2026-09-20

### Fixed

- Commands no longer crash on a flat document — a note with a few hundred headings, paragraphs or list items in a row and no nesting used to abort the process while the library was loading.

## [0.24.1](https://github.com/iwe-org/iwe/compare/iwe-v0.24.0...iwe-v0.24.1) - 2026-09-16

### Fixed

- `create`, `normalize --key` and `rename` refuse a key with a `..` segment or a leading `/` instead of writing, rewriting or moving a file outside the workspace. A document write that fails now prints an error instead of a panic.
- `normalize` no longer rewrites documents it does not change. Run over a whole library it wrote every file unconditionally, giving all of them the same modification time and losing the library's edit history; it now writes only the documents whose formatting actually moved. `normalize --key` already behaved this way. The same guard now covers `update`, `rename`, `attach`, `extract`, `inline` and `squash`, which wrote unconditionally when a change turned out to be a no-op.

## [0.24.0](https://github.com/iwe-org/iwe/compare/iwe-v0.23.2...iwe-v0.24.0) - 2026-09-08

### Added

- `--filter '$key: { $startsWith: notes/ }'` selects documents by key prefix. The prefix is a case-sensitive string, not a path segment, so `notes` also matches the hub note `notes` and a sibling directory like `notes-archive/`; write the trailing separator to mean the directory alone.

## [0.23.2](https://github.com/iwe-org/iwe/compare/iwe-v0.23.1...iwe-v0.23.2) - 2026-09-08

### Fixed
- `iwe normalize` no longer turns a wrapped paragraph into a list, quote, heading, code block or HTML when `wrap_column` moves a marker such as `-`, `#`, `>`, `1.`, ```` ``` ````, `~~~`, `<div>` or a lone `---` to the start of a line — those markers are escaped now, and the HTML case used to drop the rest of the paragraph

## [0.23.1](https://github.com/iwe-org/iwe/compare/iwe-v0.23.0...iwe-v0.23.1) - 2026-09-06

### Fixed
- `iwe stats` no longer reports links with a URI scheme (`tel:`, `ftp:`, `file:`, …) as broken — they are external links, not document references
- `[[target]]` resolves to `Target.md`, and `iwe normalize` rewrites and shortens such links to the document they point at
- `iwe normalize` keeps existing line breaks when `wrap_column` and `preserve_newlines` are both set (the two options together used to collapse a paragraph into a single reflowed block)
- `iwe normalize` applies `preserve_newlines` and `wrap_column` to djot documents, which previously ignored both
- `iwe normalize` no longer turns an escaped block marker at the start of a djot paragraph (`\- `, `\# `, `\> `, `1\. `, `\|`) into a real list, heading, quote or table

## [0.23.0](https://github.com/iwe-org/iwe/compare/iwe-v0.22.0...iwe-v0.23.0) - 2026-08-30

### Added
- `iwe docs query-schema` prints a JSON Schema (draft 2020-12) for the query language, also published at `https://iwe.md/schemas/query/draft/2026-08/schema` so an editor, an agent or another schema can point at it; it is checked against the parser on every example in `iwe docs query`

### Changed
- `injection` slices are plain queries: each is a `filter` and/or a `sort` with an optional `heading` and `limit`, and session start lists what they select from the store minus `MEMORY` and `queries` (previously every slice was ANDed with `knowledge_filter`, and `recent: true` / `changed: true` were separate sources)
- `iwe internal claude session brief` prints what session start lists (previously the knowledge filter and a recent section ordered by `recency_field`)
- `iwe internal claude enable` no longer stamps `created` on `MEMORY.md`, and writes an explicit `injection` slice into the frontmatter for the user to edit
- `MEMORY.md` distill knobs are one nested group: `distill.max_chunk_size` (default 25000, was `chunk_chars` at 10000), `distill.max_proposals` (was `max_proposals_per_read`) and `distill.remind_after_days` (was `remind_every_days`; `-1` now disables the reminder and `0` reminds every session, previously `0` disabled it); their `IWE_DISTILL_*` environment twins follow the path, and `iwe internal claude policy` names a legacy key it finds with its new path
- Each `injection` slice may set its own `max_tokens`; a slice with neither `limit` nor `max_tokens` lists everything it matches

### Removed
- `knowledge_filter` and `recency_field` knobs and their `IWE_*` environment twins, the `recent` and `changed` slice sources, and the `session complete` warning about a document outside the knowledge filter
- Session start no longer runs `git status`; nothing in memory assumes the store is in a git repository
- `injection_max_tokens` knob and `IWE_INJECTION_MAX_TOKENS` — the budget is per slice

## [0.22.0](https://github.com/iwe-org/iwe/compare/iwe-v0.21.0...iwe-v0.22.0) - 2026-08-29

### Changed
- `find`, `update`, `create --set` and `schema` treat frontmatter fields starting with `_`, `#` or `@` as ordinary fields and never drop them (previously hidden from output and stripped on `update`); `$`-named fields are kept and validated but cannot be targeted by `--filter`, `--sort`, `--project`, `--set` or `--unset`

## [0.21.0](https://github.com/iwe-org/iwe/compare/iwe-v0.20.1...iwe-v0.21.0) - 2026-08-29

### Added
- `iwe normalize -k <key>` normalizes only the named documents, leaves their frontmatter as written and prints only the paths that changed
- `knowledge_filter`, `recency_field`, `injection`, `max_proposals_per_read` and `remind_every_days` knobs on `MEMORY.md`
- Switching memory on installs a default `.iwe/schemas/memory.yaml` that constrains only the `created` and `session` fields
- A document written with the Write or Edit tool is normalized, checked against the schemas that bind it, and reported when it closely matches one the store already has
- A captured document under an area directory is linked into that area's hub when one exists
- Session start reports how many sessions are undistilled and, at most once per `remind_every_days`, offers to read them

### Changed
- `update` block operators (`--append`, `--replace`, `--delete`, …) given an argument that is not a YAML mapping now report the flag, the mapping shape it takes and an example (previously the raw parser error)
- Memory's own state lives under `.iwe/claude/`, outside the graph (previously `sessions/<id>` documents in the store). The default `knowledge_filter` is `{ $key: { $nin: [MEMORY, queries] } }` (was `{ distilled_lines: { $exists: false }, $key: { $nin: [MEMORY, queries] } }`)
- The `init`, `distill` and `reflect` prompts carry procedure only; the shape of a memory document is the `MEMORY.md` policy's alone, read by section name (`## How to write it`, `## Dedup and updates`, `## Curation`)
- `/iwe:distill` asks about every candidate before anything is written — `Keep all` / `Skip all` / `Let me pick`, then one candidate at a time for a handful, or a numbered list with batched multi-select questions for more — and reads a backlog with one reader per session, so a fact several sessions raised is asked about once (previously it walked the backlog session by session and re-proposed what recurred)
- Reading a session can now run unattended; selection never does
- `/iwe:init` sets memory up and hands the sessions on disk to `/iwe:distill`; it reads none of them itself
- The session-start block's closing lines come from the policy's `## At session start` section (previously hard-coded)
- `iwe create` and `iwe update --content` normalize the body on the way in, leaving the frontmatter as written

### Removed
- Automatic capture: nothing reads a transcript on its own any more, and the chunks it kept under `.iwe/claude-sessions/` are gone
- The `sweep_threshold_lines`, `max_chunks_per_sweep`, `max_items_per_chunk` and `inflight_ttl_minutes` knobs; a policy that still sets one is ignored

## [0.20.1](https://github.com/iwe-org/iwe/compare/iwe-v0.20.0...iwe-v0.20.1) - 2026-08-24

Workspace version bump — no user-visible changes in this crate.

## [0.20.0](https://github.com/iwe-org/iwe/compare/iwe-v0.19.1...iwe-v0.20.0) - 2026-08-23

### Added
- `iwe internal` — hidden commands backing the Claude Code memory integration: enabling memory, session hooks, transcript digests, and the capture queue an agent works through
- Capture chunks — the raw transcript digests the memory queue serves — live under `.iwe/claude-sessions/` at the workspace root (or `$IWE_MEMORY_STATE`), ignored by git and outside the graph; only the `MEMORY.md` policy and the `sessions/<id>` records are store documents
- `iwe init` offers to enable Claude memory when a `.claude/` directory is present, defaulting to no
- `iwe delete -k <key>` — the same key flag `retrieve` and `update` take, alongside the existing positional
- `iwe internal claude prompt <init|distill|reflect|distill-agent>` prints the instructions the memory plugin's skills and agent follow, so the plugin ships only frontmatter and the text always matches the installed binary
- `iwe docs agent` — the policy an agent follows to use this CLI, served by the binary so the published skill never lags the release

### Changed
- `iwe init` asks a separate question before adding the `AGENTS.md` section and registering the `.mcp.json` server, defaulting to no (previously confirming the detected settings wrote both files)
- The `AGENTS.md` section `iwe init` writes explains the graph principles and points at `iwe help` and `iwe docs` (previously it listed specific commands and detected store conventions)
- `schema validate` warns on stderr when its bindings match no documents (previously a silent exit 0)
- Unknown keys in `.iwe/config.toml` are rejected with a parse error (previously silently ignored)

### Fixed
- The `unknown projection source` error names the fix: frontmatter fields are bare names (`type`, not `$type`)

## [0.19.1](https://github.com/iwe-org/iwe/compare/iwe-v0.19.0...iwe-v0.19.1) - 2026-08-14

Workspace version bump — no user-visible changes in this crate.

## [0.19.0](https://github.com/iwe-org/iwe/compare/iwe-v0.18.1...iwe-v0.19.0) - 2026-08-07

### Added
- `iwe init --okf` scaffolds an [Open Knowledge Format](https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md) v0.2 bundle: it writes the three conformance schemas into `.iwe/schemas/`, binds them in the configuration, sets `refs_extension` to `.md`, and creates a bundle-root `index.md` carrying `okf_version` when none exists. An existing `index.md` is left alone, and an explicit `--refs-extension` still wins.
- `!` negation in schema binding `match` patterns in `.iwe/config.toml` — patterns apply in order and the last matching one decides, gitignore-style, so a catch-all binding like `match = ["data/**", "!data/index"]` skips a reserved key and a later pattern can re-include what an earlier `!` removed.

## [0.18.1](https://github.com/iwe-org/iwe/compare/iwe-v0.18.0...iwe-v0.18.1) - 2026-08-02

### Fixed
- `iwe normalize` no longer empties links pointing at a hub document in a parent directory. A link from `a/b.md` to `a.md` stays `../a` (previously it was rewritten to an empty target).
- `iwe rename` and `iwe delete` now update links inside table cells, which used to silently keep pointing at the old document.

## [0.18.0](https://github.com/iwe-org/iwe/compare/iwe-v0.17.0...iwe-v0.18.0) - 2026-08-01

Workspace version bump — no user-visible changes in this crate.

## [0.17.0](https://github.com/iwe-org/iwe/compare/iwe-v0.16.0...iwe-v0.17.0) - 2026-07-28

### Added
- `iwe create` creates documents in two explicit modes: content mode (`iwe create <key> --content`, or piped input) writes the complete document you pass byte for byte, and template mode (`--template NAME`) composes it from a named template, with your frontmatter written above the rendered output. Both accept `--strict` to validate against the document schema before writing.
- `iwe create --var NAME=VALUE` sets one template variable and uses the value verbatim as a string, so markdown like `--var body='## Notes'` arrives untouched; `--vars-yaml` and `--vars-json` take all the variables at once and keep their types, so templates can branch on booleans and loop over lists. `--set FIELD=VALUE` sets one frontmatter field written above the rendered document, repeat it for more. All of them require `--template`.

### Fixed
- `iwe update -c` no longer strands new frontmatter below the old block: content that carries its own frontmatter now replaces the existing one, and frontmatter closed with `...` is preserved (previously discarded).

## [0.16.0](https://github.com/iwe-org/iwe/compare/iwe-v0.15.0...iwe-v0.16.0) - 2026-07-26

Workspace version bump — no user-visible changes in this crate.

## [0.15.0](https://github.com/iwe-org/iwe/compare/iwe-v0.14.0...iwe-v0.15.0) - 2026-07-22

### Added
- `stats similarity --threshold` (`-t`) — sets how close two pages must be to be reported as a match, defaulting to the previous fixed level of `0.85`; lower values list looser matches, higher values only closer ones.

## [0.14.0](https://github.com/iwe-org/iwe/compare/iwe-v0.13.0...iwe-v0.14.0) - 2026-07-21

### Added
- `docs` subcommand — prints the embedded query language, configuration, and document schema references (`iwe docs query`, `iwe docs config`, `iwe docs schema`); bare `iwe docs` lists the topics.
- `init` now fits the configuration to the existing files instead of writing a fixed template — it detects the library directory, source format, link style and path conventions, date formats, key naming, search language, and the markdown formatting tokens, and labels every value detected, assumed, or overridden.
- `init` measures how many files `iwe normalize` would rewrite under both the detected settings and the iwe defaults, and reports the two side by side before writing anything.
- `init` flags: `--auto` (`-y`) writes without prompting, `--dry-run` prints the proposal and writes nothing, `--defaults` keeps the old fixed template, `--json` emits a machine-readable report.
- `init` per-setting overrides applied on top of detection: `--library`, `--link-format`, `--refs-extension`, `--format`, `--date-format`.
- `init` reports findings that map to no setting — CRLF endings, setext headers, embeds and callouts, tag styles, frontmatter fields, duplicate titles, filename case collisions, and unresolved links.
- `init` can add an `<!-- iwe -->` section to `AGENTS.md` describing the graph's conventions and register the `iwec` MCP server in `.mcp.json`, offered when the directory already shows signs of agent use; the files are only written after an interactive confirmation — otherwise the snippets are printed instead.

### Changed
- `squash` keeps the source document's YAML frontmatter in its output (previously dropped).
- `init` at a terminal lists every setting with the detected value, marks the rows where detection differs from the defaults, and asks one question: write the detected settings or the defaults; with no terminal attached it behaves as `--auto` (previously it always wrote the fixed template with no output).
- `init` writes each detected value with a comment citing its evidence, and emits configuration sections in a stable order (previously the generated file's section order varied between runs).
- `init` sets the `link_type` of the generated `extract`, `extract_all`, and `link` actions to the chosen link format (was always `markdown`).
- `init` exits 2 when `.iwe` already exists and reports it on stderr (was: exit 0 with a message only visible under `--verbose`).

### Fixed
- Processing a document with an indented HTML block no longer crashes.

## [0.13.0](https://github.com/iwe-org/iwe/compare/iwe-v0.12.0...iwe-v0.13.0) - 2026-07-15

### Added
- `--filter` relational operators gain a `$size` count predicate — `--filter '$includedBy: { $size: 0 }'` finds roots, `--filter '$includes: { $size: 0 }'` finds leaves, `--filter '$referencedBy: { $size: { $gte: 5 } }'` finds hubs.

### Changed
- `--filter` relational operators default to direct edges (`maxDepth` / `maxDistance` 1) when the bound is omitted; an unbounded walk is now spelled `maxDepth: 0` / `maxDistance: 0` (was: omitting the bound meant unbounded). The structural anchor flags are unaffected — `--included-by KEY` was already direct and `--included-by KEY:0` is still unbounded.

## [0.12.0](https://github.com/iwe-org/iwe/compare/iwe-v0.11.0...iwe-v0.12.0) - 2026-07-12

### Added
- `refs_text` markdown option — `preserve` (default) keeps each markdown link's text as written; `normalize` makes `iwe normalize` and document output rewrite the text to the linked document's title.
- `iwe stats similarity` — list mutually near-identical page pairs across the store, each pair once and tab-separated in alphabetical order (forward matches computed once per page, concurrently).
- `iwe stats` gains an `Orphans` section listing every page with no incoming links (`index` pages are exempt as intentional entry points); per-document stats (`-k`) gain a `Similar page` line (markdown) / `similarPages` array (JSON/YAML) of near-identical documents.
- `iwe schema validate` — validate documents against the schemas bound to them by the `[schemas]` config section (each entry names a schema file in `.iwe/schemas/` and a glob that binds it to document keys). Reports violations as `-f text` (default) or `-f json`, and accepts the universal filter flags to scope the check. Exits `1` when any document has violations, `2` on a config or schema-file error, `0` when clean. Bare `iwe schema` still infers the frontmatter schema.
- `iwe schema validate --schema-file <PATH>` — validate the selected documents (`-k` or the filter flags) against a schema file directly, bypassing the `[schemas]` config bindings, for ad-hoc checks; violations are reported under the file's stem.
- `iwe schema validate --explain` — print the binding trace (which section and block bound to which schema entry, `additional` for the rest) instead of validating, to see how the greedy matcher reads a document against a schema.

### Changed
- `iwe normalize` and document rendering keep markdown link text as written by default; set `refs_text` to `normalize` to rewrite each link's text to the linked document's title (previously always rewritten).
- `update --strict` and `delete --strict` now reject a write that would leave a touched document violating its bound schema, aborting with exit `2` and the violation report before anything is written; previously `--strict` enforced only the `--expect` guards.
- `update --strict` and `delete --strict` also print non-blocking stats warnings to stderr after the schema gate — orphan pages and dangling links across the store, plus (on `update`) near-identical pages among the changed documents. They never change the exit code or block the write.

## [0.11.0](https://github.com/iwe-org/iwe/compare/iwe-v0.10.0...iwe-v0.11.0) - 2026-07-10

### Added
- `new --key <KEY>` — create a document at an explicit key, bypassing the template's key derivation. Subdirectory keys (e.g. `people/ada`) are allowed; omit the file extension.
- `new --if-exists fail` — report an error and exit non-zero when the document already exists. It is the default when `--key` is given (an explicit key asserts an identity), where previously an existing key silently gained a `-1` suffix.
- `retrieve --expand-includes` / `--expand-included-by` / `--expand-references` / `--expand-referenced-by` — one flag per expansion direction, each taking an optional depth (bare flag = one level, `0` = unbounded, omitted = not followed). `--expand-referenced-by` (pull documents that reference a seed) and transitive `--expand-references` are new directions.
- `retrieve --lexical` / `--fuzzy` — a one-shot form that searches for seed documents within the candidate set (`-k` / `--filter` / anchors) and then expands the graph around the ordered seeds.
- `retrieve --max-documents N` — cap the number of documents returned after expansion, trimming periphery documents first (`0` = unlimited).

### Changed
- `retrieve --limit` now caps the selected seed documents **before** expansion — top-N by relevance when searching, the first N of the selection otherwise (previously it capped the number of documents returned after expansion; use `--max-documents` for that).
- `retrieve` no longer expands by default: with no `--expand-*` flag (and no deprecated flag) it returns the requested document(s) only. The previous implicit `-d 1 -c 1` is now written explicitly as `--expand-includes 1 --expand-included-by 1`.

### Deprecated
- `retrieve -d` / `--depth`, `-c` / `--context`, `-l` / `--links` — retained as hidden aliases for `--expand-includes N` / `--expand-included-by N` / `--expand-references 1` (keeping their legacy `0` = off meaning). Passing one together with its `--expand-*` counterpart is an error.

## [0.10.0](https://github.com/iwe-org/iwe/compare/iwe-v0.9.0...iwe-v0.10.0) - 2026-07-09

### Added
- `refs_path` markdown option — set it to `absolute` to write links as root-absolute paths (`/dir/note.md`) on normalize, instead of the default paths relative to the linking document.

### Fixed
- Root-absolute links (a leading `/`, such as `/dir/note.md`) and links carrying a `#fragment` now resolve from any directory. Previously such links were dropped from the graph unless the linking file sat at the library root, so `tree`, `stats`, `retrieve`, and backlinks under-reported references.

## [0.9.0](https://github.com/iwe-org/iwe/compare/iwe-v0.8.0...iwe-v0.9.0) - 2026-07-09

### Added
- `--project` / `--add-fields` accept block-addressed sources: `{ $content: PREDICATE }` narrows a document's body to the selected blocks (rendered at their original depth), `$blocks` / `{ $blocks: PREDICATE }` lists each selected block as `type` / `path` / `text` data, and `{ $matches: REGEX }` greps matching lines with their section paths.
- `find` markdown output renders `$blocks` and `$matches` entries one line each as `key › section path › text`, and switches to the fenced-block form with the narrowed body when a parameterized `$content` field is projected.
- `--project` accepts a bare block predicate — `--project '$header: {}'` renders each document's body narrowed to the selected blocks (the headers-only form) under `key` and `content` fields, so `--format json`/`yaml` output keeps the document identity that the markdown fence already carries.
- `update` gains a block-edit flag per operator — `--replace`, `--replace-text`, `--insert-before`, `--insert-after`, `--append`, `--delete` — each taking a `{ <selector>, payload }` mapping and composing with `--set` / `--unset` into one atomic update. A validation failure (unmet `expect`, overlapping selections, incompatible target) prints the offending blocks and exits non-zero without writing. `--replace-text` accepts a `from`-less argument (`{ $header: Goals, to: Aims }`) that rewrites the block's entire own text — the clean way to rename a header or restate a line.
- A block edit targeting a `$header` acts on the heading line alone: `--delete '{ $header: Goals }'` dissolves the section (contents re-attach to the parent and re-level) and `--replace '{ $header: Goals, content: "## Aims" }'` retitles it (contents kept), while `--delete '{ $section: Goals }'` removes the whole tree. `--insert-after '{ $header: Goals, content: ... }'` adds content at the top of the section, below the heading line.
- `update` and `delete` gain `--expect` — a document-level guard asserting the number of matched documents (`N` or `{ min, max }`); on a mismatch the command lists the matched documents as `key › title` and exits non-zero without writing. Both also gain `--strict`, which requires an `expect` guard on every mutating application (the document-level `--expect` and each block operator's `expect`) and aborts before writing if any is missing; `--dry-run` is exempt so counts can be learned.
- `find --blocks PRED` adds a `blocks` field listing each block matching the predicate (lowers to `addFields: { blocks: { $blocks: PRED } }`), and `find --matches PATTERN` restricts results to documents whose content matches PATTERN and adds a `matches` grep field (lowers to a `$content` membership filter plus `addFields: { matches: { $matches: PATTERN } }`).
- `find --filter` accepts the `$content` block-membership operator — `--filter '$content: { $header: Status }'` selects documents that contain at least one block satisfying the predicate.

### Changed
- `update -k` / `--key` is repeatable, matching `find`: one key lowers to `$eq`, two or more to `$in` (body-overwrite mode still takes exactly one). Previously it accepted a single key only.
- `update` writes only documents whose rendered content actually changes and reports honestly — `Updated N document(s)` when every matched document changed, `Matched N document(s), M changed` otherwise (`No documents matched` when none) — so a no-op edit (e.g. `expect: 0`) leaves the file, and its mtime, untouched.

### Fixed
- `--project` / `--add-fields` now parse the argument as a YAML mapping whenever it contains a `:` or `{`, and report a parse error on malformed input instead of silently falling back to the comma list. Previously an unbraced multi-field mapping like `--project 'a: { $content: ... }, b: { $content: ... }'` failed the YAML parse, degraded to the comma list, and emitted `a: null, b: null` with no error. The comma list keeps the `name`, `name=source`, and bare `$selector` forms; write multi-field or block projections as a braced mapping.

## [0.8.0](https://github.com/iwe-org/iwe/compare/iwe-v0.7.0...iwe-v0.8.0) - 2026-07-07

### Added
- `find` gains explicit `--fuzzy` (subsequence match on document title and key) and `--lexical` (BM25 full-text scoring over title and body) query flags; supplying both fuses the two result sets with Reciprocal Rank Fusion. Set the stemming language for lexical search with `[search] language` in `.iwe/config.toml`.
- `find --lexical` prints a warning when the query reduces to only stop words after stemming, so an empty result set is explained instead of looking like an empty index.

### Fixed
- `find` and `retrieve` truncation warning now suggests only the limits that actually apply (`--limit`, `--max-tokens`, `--max-document-tokens`) instead of always naming `--max-tokens`, which does nothing for a metadata-only index bounded by `--limit`.

### Deprecated
- `find`'s bare positional query defaults to fuzzy matching and now prints a warning on stderr; it will be removed in a future release. Use `--fuzzy` or `--lexical` instead.

## [0.7.0](https://github.com/iwe-org/iwe/compare/iwe-v0.6.1...iwe-v0.7.0) - 2026-07-03

### Added
- `retrieve --limit`, and `--max-tokens` / `--max-document-tokens` on `retrieve` and `find`, to bound output for context-limited callers. `0` disables a limit. A `warning:` line is printed to stderr when output is truncated.

### Changed
- `find` markdown output is now a compact index (one line per document) instead of full document blocks; a document body is rendered only when the projection includes `$content` (via `--project` / `--add-fields`). Use `retrieve` for full content.

### Removed
- `retrieve --no-content` — removed; `retrieve` always returns content. Use `find` for a metadata-only index.
- `retrieve --dry-run` — removed.

## [0.6.1](https://github.com/iwe-org/iwe/compare/iwe-v0.6.0...iwe-v0.6.1) - 2026-07-03

### Fixed
- `retrieve --backlinks` can now be turned off: `--backlinks false` disables incoming references, while a bare `--backlinks` (and the default) still includes them. Previously the flag was stuck on and `--backlinks false` was rejected outright.
- `stats -k <key>` accepts a key written with a `.md`/`.dj` extension (`stats -k note.md`) instead of reporting the document as not found.
- `find --format keys` combined with `--project` now prints the matched keys instead of nothing.
- `attach` reports an error and exits instead of crashing when an action's `key_template` or `document_template` is malformed; `attach --list` and `--dry-run` are affected too.
- `schema` and `find --filter '{$type: datetime}'` no longer crash when a document holds a datetime value with multibyte characters.

## [0.6.0](https://github.com/iwe-org/iwe/compare/iwe-v0.5.0...iwe-v0.6.0) - 2026-06-27

### Added
- `preserve_newlines` config option keeps each line of a paragraph on its own line during `normalize` instead of joining them with spaces, so source files written with one sentence per line (semantic line breaks) survive formatting (default off).

### Fixed
- `normalize` no longer collapses nested or multi-paragraph djot list items onto one line; the blank line that keeps them separate is preserved so the list survives repeated runs.
- Commands no longer crash on a djot document that contains a reference link definition or a definition list.
- `normalize` keeps the word boundary at a hard line break instead of running the surrounding words together.
- `normalize` preserves djot task list checkboxes (`- [ ]` / `- [x]`), display math (`$$`), and autolinks (`<url>`) instead of mangling them.

## [0.5.0](https://github.com/iwe-org/iwe/compare/iwe-v0.4.0...iwe-v0.5.0) - 2026-06-23

### Added
- `format` config option (`markdown` | `djot`, default `markdown`) selects the document format, with a matching `[djot]` options table. With `format = "djot"`, `iwe` reads, normalizes, exports, and creates [djot](https://djot.net/) documents and works with `.dj` files instead of `.md`.

## [0.4.0](https://github.com/iwe-org/iwe/compare/iwe-v0.3.2...iwe-v0.4.0) - 2026-06-22

### Fixed
- Normalization now preserves escaped Markdown literals (such as `\*text\*`, a leading `\#`, or `\[label\](url)`) instead of dropping the backslashes and re-interpreting the text as live markup.

## [0.3.2](https://github.com/iwe-org/iwe/compare/iwe-v0.3.1...iwe-v0.3.2) - 2026-06-05

Workspace version bump — no user-visible changes in this crate.

## [0.3.1](https://github.com/iwe-org/iwe/compare/iwe-v0.3.0...iwe-v0.3.1) - 2026-06-03

Workspace version bump — no user-visible changes in this crate.

## [0.3.0](https://github.com/iwe-org/iwe/compare/iwe-v0.2.0...iwe-v0.3.0) - 2026-06-02

### Added

- `markdown.wiki_link_path` config option (`preserve` | `full` | `short`, default `preserve`) controls how `iwe normalize` and `iwe export` write the path inside a wiki link: `preserve` keeps each link as typed, `full` rewrites to the target's full key path, and `short` rewrites to the shortest unambiguous suffix. `iwe init` now writes the option in the generated config.

### Changed

- `iwe normalize` now recognizes task-list markers in list items (`- [ ]`, `- [x]`) and normalizes `[X]` to lowercase `[x]`
- List items are now a distinct node type rather than sections, so `iwe stats` no longer counts them toward the section total and `iwe extract` no longer lists them as extractable sections (section and `--block` numbers shift accordingly)

### Fixed

- Wiki link shortening no longer rewrites a link whose target is missing from the document set onto an unrelated document that shares the same file name; such links keep their full path.
## [0.2.0](https://github.com/iwe-org/iwe/compare/iwe-v0.1.10...iwe-v0.2.0) - 2026-06-02

### Added

- `markdown.formatting.ordered_list_content_indent` and `markdown.formatting.bullet_list_content_indent` config options set the minimum indentation for list item content and continuation lines (accepts `2`–`4`); set either to `4` for MkDocs-style alignment (`1.  item` / `-   item` with 4-space continuation) instead of the default single space after the marker

### Fixed

- `iwe normalize` now renders a list as loose (a blank line between items) when any item contains a code block, table, blockquote, or horizontal rule, so a following item is no longer glued directly under the preceding item's block (previously only items with multiple paragraphs triggered loose rendering)

## [0.1.10](https://github.com/iwe-org/iwe/compare/iwe-v0.1.9...iwe-v0.1.10) - 2026-05-30

### Fixed

- `iwe normalize` now inserts a blank line between a list item's text and an adjacent code block, table, blockquote, or horizontal rule (previously the block was glued directly under the item text)

## [0.1.9](https://github.com/iwe-org/iwe/compare/iwe-v0.1.8...iwe-v0.1.9) - 2026-05-27

Workspace version bump — no user-visible changes in this crate.

## [0.1.8](https://github.com/iwe-org/iwe/compare/iwe-v0.1.7...iwe-v0.1.8) - 2026-05-23

### Added

- `iwe normalize` honors three new `[markdown.formatting]` options: `wrap_column` wraps paragraphs at the configured column, `preserve_line_breaks` keeps hard line breaks instead of dropping them, and `line_break_style` (`"backslash"` | `"spaces"`, default `"backslash"`) selects how preserved breaks are emitted.

## [0.1.7](https://github.com/iwe-org/iwe/compare/iwe-v0.1.6...iwe-v0.1.7) - 2026-05-20

Workspace version bump — no user-visible changes in this crate.

## [0.1.6](https://github.com/iwe-org/iwe/compare/iwe-v0.1.5...iwe-v0.1.6) - 2026-05-17

Workspace version bump — no user-visible changes in this crate.

## [0.1.5](https://github.com/iwe-org/iwe/compare/iwe-v0.1.4...iwe-v0.1.5) - 2026-05-16

### Fixed

- `iwe normalize` preserves links to non-markdown files (e.g. `foo.html`, `foo.pdf`) instead of appending `.md` to them
- `iwe attach` writes the link with a path relative to the target file's directory and honours `markdown.refs_extension`

### Changed

- `iwe attach` creates new target documents from `document_template` (was a synthesised `# <action title>` heading)

## [0.1.4](https://github.com/iwe-org/iwe/compare/iwe-v0.1.3...iwe-v0.1.4) - 2026-05-15

### Added

- `iwe completions <SHELL>` subcommand — prints a shell completion script to stdout for `bash`, `elvish`, `fish`, `nushell`, `powershell`, or `zsh`

### Fixed

- `iwe normalize` no longer corrupts links that contain a fragment anchor when `refs_extension` is set — the extension was being appended after the fragment, producing malformed URLs

## [0.1.3](https://github.com/iwe-org/iwe/compare/iwe-v0.1.2...iwe-v0.1.3) - 2026-05-05

Workspace version bump — no user-visible changes in this crate.

## [0.1.2](https://github.com/iwe-org/iwe/compare/iwe-v0.1.1...iwe-v0.1.2) - 2026-05-04

### Changed

- `--filter` accepts the natural form `{type: tracker, $or: [...]}` directly — bare field keys may be mixed with `$and`/`$or`/`$nor`/`$key`/graph operators at the filter root and inside logical-operator branches, combining via implicit AND (previously rejected; required the explicit `{$and: [{type: tracker}, {$or: [...]}]}` rewrite).
- `--not-in KEY` deprecation warning now points to `--filter '$nor: [{ $includedBy: ... }]'` (was: `--filter '$not: { $includedBy: ... }'`).

### Removed

- Top-level `$not` in `--filter` expressions. `$not` is now field-level only (matching MongoDB): `--filter 'priority: { $not: { $gt: 5 } }'` still works; `--filter '$not: { status: archived }'` is now a parse-time error and should be rewritten as `--filter '$nor: [{ status: archived }]'`. The error message points to `$nor`.

## [0.1.1](https://github.com/iwe-org/iwe/compare/iwe-v0.1.0...iwe-v0.1.1) - 2026-05-03

### Added

- `iwe schema` command for frontmatter structure analysis — emits per-field type distribution, coverage, and distinct values; supports `-f markdown|json|yaml`, `--field NAME` to scope output, and the universal filter flags ([#274](https://github.com/iwe-org/iwe/pull/274))

## [0.1.0](https://github.com/iwe-org/iwe/compare/iwe-v0.0.70...iwe-v0.1.0) - 2026-05-01

### Added

- `iwe count` command — returns an integer count of matched documents, mirroring the `find` filter semantics
- Universal `--filter "<YAML>"` flag for inline query expressions on `find`, `count`, `retrieve`, `tree`, `export`, `delete`, and `update`
- Structural anchor flags — `-k/--key` (repeatable), `--includes`, `--included-by`, `--references`, `--referenced-by`, with `KEY[:DEPTH]` syntax
- `--max-depth` and `--max-distance` defaults applied to anchor flags lacking an explicit colon-suffix
- `--project f1,f2` and `-f json` on `find`, `tree`, and `retrieve` for projecting frontmatter fields into structured output
- `iwe update` command with body-overwrite (`-k -c`) and frontmatter mutation (`--filter` + `--set`/`--unset`) modes, plus `--dry-run`
- `retrieve --children` flag to populate the `includes` array independently of `--no-content`
- `retrieve --dry-run` honors `-f json|yaml` and emits a structured `{documents, lines}` object in those formats
- `tree --project f1,f2` to add user frontmatter fields to each tree node alongside `key`, `title`, `children`

### Changed

- Help text refreshed across `count`, `delete`, `extract`, `find`, `inline`, `rename`, `retrieve`, `stats`, `tree`, and `update`
- `find` JSON/YAML output is now a bare array of result objects (the `{query, limit, total, results}` envelope is removed)
- `retrieve` JSON/YAML output is now a bare array of document objects (the `{documents}` envelope is removed)
- `find` result objects flatten user frontmatter at the top level alongside `key`, `title`, `includedBy`; the nested `frontmatter` object is removed
- `retrieve` `includes` entries now carry `sectionPath` (unified `EdgeRef` shape with `includedBy` and `referencedBy`)
- `retrieve --no-content` no longer populates `includes` — use `--children` for that, and combine with `--no-content` for metadata-only output with edges
- `tree` JSON/YAML always emits `children: []` for leaf nodes (previously omitted)
- Markdown frontmatter rendered by `retrieve` uses `includedBy` / `referencedBy` instead of `parents` / `back-links`
- `stats -k KEY` rejects `-f markdown` and `-f csv` at parse time (was silently falling through to JSON)

### Removed

- `--roots` flag — removed

### Deprecated

- `--in`, `--in-any`, `--not-in`, `--refs-to`, `--refs-from` retained as hidden aliases for the new spec-named structural anchor flags

## [0.0.70](https://github.com/iwe-org/iwe/compare/iwe-v0.0.69...iwe-v0.0.70) - 2026-04-25

### Added

- Add --in structural set selector across read commands ([#269](https://github.com/iwe-org/iwe/pull/269))
- Add time format in addition to date format ([#268](https://github.com/iwe-org/iwe/pull/268))

### Other

- Update readme

## [0.0.68](https://github.com/iwe-org/iwe/compare/iwe-v0.0.67...iwe-v0.0.68) - 2026-04-22

### Fixed

- Index links inside the tables ([#255](https://github.com/iwe-org/iwe/pull/255))

## [0.0.66](https://github.com/iwe-org/iwe/compare/iwe-v0.0.65...iwe-v0.0.66) - 2026-04-04

### Added

- List broken links in the stats command output  ([#252](https://github.com/iwe-org/iwe/pull/252))

## [0.0.65](https://github.com/iwe-org/iwe/compare/iwe-v0.0.64...iwe-v0.0.65) - 2026-03-28

### Added

- Local dates and time components in the templates ([#245](https://github.com/iwe-org/iwe/pull/245))

## [0.0.63](https://github.com/iwe-org/iwe/compare/iwe-v0.0.62...iwe-v0.0.63) - 2026-03-20

### Added

- Search by document title, parent document titles and the document key instead of document path ([#231](https://github.com/iwe-org/iwe/pull/231))

### Other

- Removing unwarp's for stability and code style improvements ([#229](https://github.com/iwe-org/iwe/pull/229))

## [0.0.62](https://github.com/iwe-org/iwe/compare/iwe-v0.0.61...iwe-v0.0.62) - 2026-03-19

### Added

- [**breaking**] CLI tree command for documents hierarchy exploration ([#228](https://github.com/iwe-org/iwe/pull/228))
- CLI commands for graph transformations ([#227](https://github.com/iwe-org/iwe/pull/227))

## [0.0.61](https://github.com/iwe-org/iwe/compare/iwe-v0.0.60...iwe-v0.0.61) - 2026-03-16

### Other

- update Cargo.lock dependencies

## [0.0.59](https://github.com/iwe-org/iwe/compare/iwe-v0.0.58...iwe-v0.0.59) - 2026-01-10

### Other

- update Cargo.lock dependencies

## [0.0.58](https://github.com/iwe-org/iwe/compare/iwe-v0.0.57...iwe-v0.0.58) - 2026-01-10

### Added

- `iwe new` command ([#201](https://github.com/iwe-org/iwe/pull/201))

## [0.0.56](https://github.com/iwe-org/iwe/compare/iwe-v0.0.55...iwe-v0.0.56) - 2025-11-11

### Other

- Lint fixes ([#182](https://github.com/iwe-org/iwe/pull/182))
- Fix test on release only target ([#181](https://github.com/iwe-org/iwe/pull/181))

## [0.0.51](https://github.com/iwe-org/iwe/compare/iwe-v0.0.50...iwe-v0.0.51) - 2025-10-14

### Added

- Statistics in CSV and Markdown formats ([#166](https://github.com/iwe-org/iwe/pull/166))

## [0.0.46](https://github.com/iwe-org/iwe/compare/iwe-v0.0.45...iwe-v0.0.46) - 2025-09-20

### Other

- update Cargo.toml dependencies

## [0.0.44](https://github.com/iwe-org/iwe/compare/iwe-v0.0.43...iwe-v0.0.44) - 2025-09-07

### Added

- Honor .gitignore files ([#141](https://github.com/iwe-org/iwe/pull/141))
- Include/exclude headers structure in DOT exports ([#120](https://github.com/iwe-org/iwe/pull/120))

## [0.0.43](https://github.com/iwe-org/iwe/compare/iwe-v0.0.42...iwe-v0.0.43) - 2025-09-05

### Added

- Add --verbose flag for CLI and more debug logs ([#137](https://github.com/iwe-org/iwe/pull/137))

## [0.0.42](https://github.com/iwe-org/iwe/compare/iwe-v0.0.41...iwe-v0.0.42) - 2025-09-04

### Other

- Update Cargo.lock dependencies

## [0.0.41](https://github.com/iwe-org/iwe/compare/iwe-v0.0.40...iwe-v0.0.41) - 2025-09-01

### Fixed

- Do not remove extensions from local links ([#132](https://github.com/iwe-org/iwe/pull/132))

## [0.0.40](https://github.com/iwe-org/iwe/compare/iwe-v0.0.39...iwe-v0.0.39) - 2025-08-31

### Added

- Customizable "Attach" code action for documents linking ([#128](https://github.com/iwe-org/iwe/pull/128))

## [0.0.39](https://github.com/iwe-org/iwe/compare/iwe-v0.0.38...iwe-v0.0.39) - 2025-08-28

### Fixed

- Code action should not remove YAML metadata ([#127](https://github.com/iwe-org/iwe/pull/127))

## [0.0.37](https://github.com/iwe-org/iwe/compare/iwe-v0.0.36...iwe-v0.0.37) - 2025-08-27

### Added

- Include/exclude headers structure in DOT exports ([#120](https://github.com/iwe-org/iwe/pull/120))

### Fixed

- Ignore non alphanumeric chars in search ([#119](https://github.com/iwe-org/iwe/pull/119))

## [0.0.35](https://github.com/iwe-org/iwe/compare/iwe-v0.0.34...iwe-v0.0.35) - 2025-08-21

### Added

- DOT styles ([#114](https://github.com/iwe-org/iwe/pull/114))

## [0.0.34](https://github.com/iwe-org/iwe/compare/iwe-v0.0.33...iwe-v0.0.34) - 2025-08-18

### Added

- Graphviz DOT format export support ([#109](https://github.com/iwe-org/iwe/pull/109))

## [0.0.32](https://github.com/iwe-org/iwe/compare/iwe-v0.0.31...iwe-v0.0.32) - 2025-05-31

### Other

- update Cargo.toml dependencies

## [0.0.30](https://github.com/iwe-org/iwe/compare/iwe-v0.0.29...iwe-v0.0.30) - 2025-03-30

### Other

- update Cargo.lock dependencies

## [0.0.29](https://github.com/iwe-org/iwe/compare/iwe-v0.0.28...iwe-v0.0.29) - 2025-03-29

### Fixed

- List item with dual dash "- -" causing panic ([#92](https://github.com/iwe-org/iwe/pull/92))

## [0.0.28](https://github.com/iwe-org/iwe/compare/iwe-v0.0.27...iwe-v0.0.28) - 2025-03-30

### Added

- Custom LLM code actions support for context aware updates ([#90](https://github.com/iwe-org/iwe/pull/90))

## [0.0.27](https://github.com/iwe-org/iwe/compare/iwe-v0.0.26...iwe-v0.0.27) - 2025-03-08

### Added

- Tables support ([#77](https://github.com/iwe-org/iwe/pull/77))

## [0.0.25](https://github.com/iwe-org/iwe/compare/iwe-v0.0.24...iwe-v0.0.25) - 2025-02-24

### Added

- Sub-directories support (#71)

## [0.0.24](https://github.com/iwe-org/iwe/compare/iwe-v0.0.23...iwe-v0.0.24) - 2025-02-17

### Other

- update Cargo.lock dependencies

## [0.0.23](https://github.com/iwe-org/iwe/compare/iwe-v0.0.22...iwe-v0.0.23) - 2025-02-17

### Other

- update Cargo.lock dependencies

## [0.0.22](https://github.com/iwe-org/iwe/compare/iwe-v0.0.21...iwe-v0.0.22) - 2025-02-17

### Added

- Better search results ([#61](https://github.com/iwe-org/iwe/pull/61))

## [0.0.19](https://github.com/iwe-org/iwe/compare/iwe-v0.0.18...iwe-v0.0.19) - 2025-02-16

### Added

- wiki links support (#52)
