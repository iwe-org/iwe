# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.41.1](https://github.com/iwe-org/iwe/compare/liwe-v0.41.0...liwe-v0.41.1) - 2026-12-27

### Fixed
- `included_by`, `includes` and `referenced_by` in `query::edges` return one `EdgeRef` per document and distinct `section_path`, sorted by key and then by path (previously one per document, with an arbitrary section)

## [0.41.0](https://github.com/iwe-org/iwe/compare/liwe-v0.40.0...liwe-v0.41.0) - 2026-12-24

### Added
- `render_key_template` and `ensure_unique_key` in `liwe::operations`, and `Tree::enclosing_section_id`

### Changed
- Relational filters without `$size` skip only the anchor a walk started from, giving the same documents as `$size: { $gte: 1 }` (previously the whole anchor set was dropped)

### Fixed
- `EvalError` messages for a failed `expect` with zero matched documents no longer contain a blank line before the hint

## [0.40.0](https://github.com/iwe-org/iwe/compare/liwe-v0.39.1...liwe-v0.40.0) - 2026-12-20

### Added
- `heading_anchor` and `heading_anchors` give the GitHub anchor of a heading, with `-1`, `-2` suffixes on repeated ones
- `Inline::link_urls` and `Line::link_urls` list the URLs of plain links
- `Graph::with_sources` keeps each document's source text; only graphs built with it return text from `get_document`
- `Graph::source_summary` and `Graph::content_matches` give a document's line and word counts and check whether text matches what was loaded, without keeping the text

### Changed
- `Graph` keeps document source text only when built with `with_sources` (previously every graph kept a copy of every document)
- `Graph::graph_node` returns `&GraphNode` instead of a clone, and graph nodes take about half the memory

## [0.39.1](https://github.com/iwe-org/iwe/compare/liwe-v0.39.0...liwe-v0.39.1) - 2026-12-15

Workspace version bump — no user-visible changes in this crate.

## [0.39.0](https://github.com/iwe-org/iwe/compare/liwe-v0.38.0...liwe-v0.39.0) - 2026-12-13

### Added
- `FormattingOptions::table_padding` field and `table_padding()` getter (defaults to `true`)

### Changed
- Minimum supported Rust version is now 1.100 (previously 1.82)

## [0.38.0](https://github.com/iwe-org/iwe/compare/liwe-v0.37.0...liwe-v0.38.0) - 2026-12-06

### Added
- `FormattingOptions::normalize_header_levels` field and getter
- `operations::parse_fragment_in_page` parses a markdown or djot fragment as if it sat inside a page, with that page's footnote labels; `operations::defined_footnote_labels` lists the labels a tree defines
- `BlockIndex::edit_text` and `BlockIndex::footnote_labels_within`
- `EvalError::ReplaceTextShape`, `EvalError::PayloadFrontmatter` and `EvalError::FootnoteLabelTaken`
- `extract_to_key` operation to extract a section into a document with a given key
- `Tree::extraction_parent_id` to find where the link to an extracted heading goes

### Changed
- `Node::Section` carries the heading's level step relative to its parent (`Node::Section(u8, Inlines)`, was `Node::Section(Inlines)`)
- `SectionsBuilder::new` takes a `normalize_header_levels` flag
- `BlockIndex::from_tree` takes `&FormatOptions` (was `MarkdownOptions`), and a block's own text is rendered in the workspace format with the document's escapes (previously always markdown, without line-start escapes)
- `FormattingOptions::preserve_line_breaks()` returns `true` when the option is unset (was `false`)

### Removed
- `OperationError::NoParentSection`

## [0.37.0](https://github.com/iwe-org/iwe/compare/liwe-v0.36.1...liwe-v0.37.0) - 2026-12-01

### Added
- `Inline::FootnoteReference`, `Block::FootnoteDefinition`, `Node::Footnote`, `GraphNode::Footnote`, `DocumentInline::FootnoteReference` and `DocumentBlock::FootnoteDefinition` model footnotes
- `Document` footnote lookups (`footnote_definition`, `footnote_references`, `footnote_labels`, `footnote_definition_at`, `footnote_reference_at`, `footnote_label_at`)

### Changed
- `CmarkTableWriter::new` takes the set of known `FootnoteLabels` (previously only `MarkdownOptions`)
- Markdown writer emits the code block info string right after the fence (previously separated by a space)

### Fixed
- Markdown output for a paragraph that starts with a `*`, `-` or `+` glued to a word no longer depends on how the text was split while reading, so writing it again gives the same result

## [0.36.1](https://github.com/iwe-org/iwe/compare/liwe-v0.36.0...liwe-v0.36.1) - 2026-11-29

### Changed
- `walk_md_paths` skips symlinked files (previously the file a symlink points to was loaded)

## [0.36.0](https://github.com/iwe-org/iwe/compare/liwe-v0.35.1...liwe-v0.36.0) - 2026-11-27

### Added
- `Link.document` field saying whether a link points to a note, decided when the document is read
- `document_link_path`, `document_url`, `Key::document_link_url` and `Key::from_rel_document_link` for reading and writing note links

### Changed
- `reference::Target::from_link_url` renamed to `Target::from_document_link` and expects the stored key path, without the file extension
- `Projector::project` and `Projector::resolve` take `refs_extension` and the document `Format`
- `is_document_url` no longer treats a bare `.md` or `.dj` as a note

### Fixed
- Wiki links are always note references, so dotted names like `[[notes.draft]]` resolve (previously they were taken for file links and ignored)

### Removed
- `normalize_url`, replaced by `document_link_path`

## [0.35.1](https://github.com/iwe-org/iwe/compare/liwe-v0.35.0...liwe-v0.35.1) - 2026-11-24

Workspace version bump — no user-visible changes in this crate.

## [0.35.0](https://github.com/iwe-org/iwe/compare/liwe-v0.34.0...liwe-v0.35.0) - 2026-11-21

### Added
- `Graph::resolve_existing_key` turns a user-supplied key into the key of an existing document, keeping a document extension when a document with that exact key exists

### Changed
- Ordered lists carry their start number: `OrderedList` has a `start` field, `Node::OrderedList(u64)` and `Block::OrderedList(u64, Vec<Blocks>)` take it, and `GraphBuilder::ordered_list`, `GraphBuilder::ordered_list_and` and `GraphNode::new_ordered_list` require it (previously every ordered list started at 1)
- Key filters keep keys as written (`KeyOp` constructors, anchor constructors and `$key` parsing no longer strip `.md`/`.dj`), and `evaluate` resolves them against the graph (previously the extension was always stripped when the filter was built)
- `Outcome::Update` gains a `matched` count, and `changes` lists only documents an operation actually changed (previously every matched document was listed)

### Fixed
- Code block text is written as is apart from the final newline (previously leading and trailing blank lines were trimmed)
- Markdown code block whose info string contains a backtick is written with a `~~~` fence (previously it got an invalid backtick fence)
- Block update content in `$replace`, `$insertBefore`, `$insertAfter` and `$replaceText` is parsed in the graph's format (previously always as markdown)

## [0.34.0](https://github.com/iwe-org/iwe/compare/liwe-v0.33.0...liwe-v0.34.0) - 2026-11-19

Workspace version bump — no user-visible changes in this crate.

## [0.33.0](https://github.com/iwe-org/iwe/compare/liwe-v0.32.0...liwe-v0.33.0) - 2026-11-11

### Added
- `delete_all` operation deletes a set of documents and cleans up the links to all of them in one pass
- `Graph::has_unparsed_frontmatter`, `check_frontmatter_parsed` and `EvalError::UnparsedFrontmatter` report documents whose frontmatter is not a valid YAML mapping
- `Key::has_hidden_or_empty_segment` tells whether a key would be written to a hidden file or a path with an empty segment
- `locale::is_valid_date_format` checks a strftime format string

### Changed
- List item whose first block is a quote, code block, table or HTML holds that block as one `Inline::RawInline` with format `flattened-block` (previously its text was split into `Str` words)
- Djot raw blocks other than HTML are held as `Node::Raw` with the language `=format` (previously the bare format, which wrote them back as code blocks)

### Fixed
- `inline` returns `InvalidTarget` when a document references itself instead of overflowing the stack
- Filter with an empty mapping such as `status: {}` matches only documents whose field is an empty mapping (previously it matched every document)
- `is_document_url` is false for a fragment-only link such as `#intro`, so a standalone paragraph with such a link is no longer read as a block reference to the parent directory
- Percent-encoded `#` in a link path (`%23`) is part of the document key instead of starting a fragment, and `Key::link_url` writes it back encoded
- Document title is cleared when an update removes the title, instead of keeping the old one
- Markdown writer keeps escaped characters literal in more places: block markers inside quotes and list items, `*` and `_` inside emphasis, `[` and `]` in link text and image alt text, `[[` and HTML tags split by escapes, `~~~` fences, a trailing `#` in headings, and markers at the start of a line after a preserved line break
- List item whose first block is a quote, code block, table or HTML keeps that block's text exactly, including indentation inside code (previously whitespace was collapsed)
- Markdown writer keeps two-space line breaks inside block quotes
- Block update `$insertAfter` on a `$section` with no content inserts after the section instead of nesting the new block inside it, also when the `$section` is inside `$and` or `$or`
- Djot writer escapes `<` so text such as `\<http://example.com>` is not turned into a link
- Markdown writer closes math with `$` and `$$` delimiters (previously only the opening one was written)
- Sequential document ids skip ids that are already taken instead of reusing them
- Block update `$delete` of every item in a list removes the list without leaving an extra blank line
- Frontmatter that is not a valid YAML mapping is kept as written instead of being replaced with an empty mapping
- Markdown reader treats only a `---` block at the very start of a document as frontmatter, so a later `---` block stays in the body instead of replacing the frontmatter
- `rename` returns `AlreadyExists` when the new key differs only in letter case from another document, which would be the same file on case-insensitive file systems
- `rename` and `extract` return `InvalidTarget` for a key with an empty segment or a segment starting with `.`, which would be written to a hidden file the loader never reads
- Djot writer makes a code block fence longer than any backtick run inside the code, so code that contains a fence is kept
- Djot reader keeps empty task items, and keeps the text of description list terms and table captions as paragraphs instead of dropping it
- `squash` does not expand a reference to a document that is already being expanded, so a cycle no longer repeats content or takes exponential time
- Block update on `$header` targets only the header itself even when every block under it also matches (previously the whole section was replaced or used as the anchor)
- `inline` that deletes the target also removes the other links to it from the source document
- Markdown writer escapes `&` before an entity name, `<` before an autolink, `!` before a link, and `[` whose `](` would form a link, and keeps non-breaking spaces
- Markdown and djot writers give a list that directly follows another list of the same kind the other marker (`*` or `)`), so the two lists no longer merge on the next read
- Djot writer no longer escapes `|` inside code spans in table cells, which added a backslash on every write
- Djot writer keeps escapes for list markers such as `(1)`, `a.` and `(iv)` and for `:::` at the start of a paragraph, so the text does not turn into a list or a div
- `squash` keeps an expanded reference before the later subsections of its section instead of moving it to the end, and inlines a reference without headers where it stood
- Markdown and djot writers write headings deeper than six levels as level six instead of a line of seven or more `#` that reads back as a paragraph
- Markdown writer keeps the title of external links and images, such as `[text](https://example.com "Title")`, instead of dropping it

## [0.32.0](https://github.com/iwe-org/iwe/compare/liwe-v0.31.0...liwe-v0.32.0) - 2026-11-07

### Added
- `Comment` variants on `DocumentBlock`, `DocumentInline`, `Inline`, `Node` and `GraphNode` for HTML comments (comment lines were previously dropped and inline comments read as plain text)
- `Reference.comments` field holds the comments written after a block reference
- `BlockOp::Comment` query operator and `BlockPredicate::comment` builder for the `$comment` block predicate
- `Html` variants on `DocumentBlock` (holding `HtmlBlock`), `Node`, `GraphNode` and `Block` for HTML blocks, kept as their exact source (previously dropped); `GraphNode::Comment` and `GraphNode::Html` share the `TextLeaf` struct
- `BlockType::Html` and `BlockPredicate::html` builder for the `$html` block predicate

### Changed
- Inline HTML is read as `Inline::RawInline("html", ...)` (previously `Inline::Str`), and the Markdown writer writes `html` raw inlines as they are (previously as code spans)
- Djot raw blocks with the `html` format are read as `Node::Html` (previously code blocks), and the djot writer writes raw inlines as `` `...`{=format} `` (previously the bare content)

## [0.31.0](https://github.com/iwe-org/iwe/compare/liwe-v0.30.0...liwe-v0.31.0) - 2026-11-05

### Changed
- `Inline::Image` now carries a `LinkType` and `document::Image` has a new `link_type` field, so wiki embeds round-trip as `![[...]]`

### Fixed
- Markdown writer wraps link and image destinations containing spaces or unbalanced parentheses in `<...>`
- Block update operators treat a `$section` as one whole-tree target when it follows unselected sibling blocks (previously each block in the section was a separate target)
- Email autolinks are read as `mailto:` links and written back as `<name@example.com>` (previously read as a relative link to a document)
- Section inline operation drops the inlined document's frontmatter instead of writing it into the host body

## [0.30.0](https://github.com/iwe-org/iwe/compare/liwe-v0.29.3...liwe-v0.30.0) - 2026-11-02

Workspace version bump — no user-visible changes in this crate.

## [0.29.3](https://github.com/iwe-org/iwe/compare/liwe-v0.29.2...liwe-v0.29.3) - 2026-10-28

### Added
- `Graph::root_keys` returns the sorted keys of documents that no other document includes

## [0.29.2](https://github.com/iwe-org/iwe/compare/liwe-v0.29.1...liwe-v0.29.2) - 2026-10-28

Workspace version bump — no user-visible changes in this crate.

## [0.29.1](https://github.com/iwe-org/iwe/compare/liwe-v0.29.0...liwe-v0.29.1) - 2026-10-24

### Changed
- `Target::Name` is now a struct variant `Target::Name { name, fragment }` (was `Target::Name(String)`); `Target::name` splits the `#fragment` off wiki link text

### Added
- `Target::with_name` and `with_fragment` helpers

### Fixed
- Wiki links with a `#fragment` now resolve to the note and keep the fragment on rename

## [0.29.0](https://github.com/iwe-org/iwe/compare/liwe-v0.28.0...liwe-v0.29.0) - 2026-10-20

### Added

- `Serialize` and `Deserialize` for `Inline`, `Attributes`, `Reference`, `Target`, `ReferenceType`, `LinkType` and `MathType`

### Fixed

- `MarkdownReader` keeps list item text that follows a code block, horizontal rule or heading as its own paragraph (previously the text was dropped, or merged into the heading)

## [0.28.0](https://github.com/iwe-org/iwe/compare/liwe-v0.27.0...liwe-v0.28.0) - 2026-10-17

### Added

- `collation::TitleCollator` for locale-aware text ordering (case and accents break ties only, numbers compare by value, emoji are ignored); `TitleCollator::binary()` keeps codepoint order
- `Graph::collator` and `Graph::with_collator`; the default is binary
- `locale::strip_locale_encoding`
- `Collation` and `Sort::collation`: a sort key may set `binary` or a locale tag to choose how its strings compare; `TitleCollator::for_collation` builds the matching collator

### Changed

- `sort_in_place` takes a `&TitleCollator`; `Tree::sort_children` and `Tree::is_sorted` take a comparator closure

### Fixed

- `get_locale` accepts locale strings with a `@` modifier such as `de_DE@euro`

## [0.27.0](https://github.com/iwe-org/iwe/compare/liwe-v0.26.1...liwe-v0.27.0) - 2026-10-16

### Added

- `liwe::init` module with the workspace scan, notes folder detection, environment probe and settings detection used by `iwe init`
- `liwe::fs::walk_md_paths` to list the documents under a directory, honoring `.gitignore`
- `Target` type for what a link points at: a document key for regular links, the name as written for wiki links
- `KeyIndex::target_key`, `KeyIndex::resolve`, `KeyIndex::bucket`, `KeyIndex::name_bucket`, `KeyIndex::contains` and `KeyRename` for resolving and renaming link targets
- `Graph::target_key`, `Graph::resolve`, `Graph::reference_target_key`, `Graph::get_wiki_edges_named_like` and `GraphNode::targets`

### Changed

- Wiki links are resolved against the current documents every time they are read, so creating, moving or removing a note updates backlinks and edges without re-reading the notes that link to it (previously resolved once, when the linking note was parsed)
- `Reference` and `GraphNode::Reference` hold a `target: Target` (was `key` and `url`); `Reference::plain` and `GraphBuilder::reference_with_inlines` take a `Target`
- `Inline::ref_keys`, `Line::ref_keys`, `GraphNode::ref_key`, `NodePointer::ref_key`, `Node::reference_key`, `Tree::get_all_inclusion_edge_keys` and `Tree::find_reference_key` return targets instead of keys and are renamed accordingly; `NodePointer` gains `to_target`
- `Tree::change_key` and `Inline::change_key` are replaced by `rewrite_targets`, which also reaches links inside link text and images
- `Tree::remove_inclusion_edges_to` and `Tree::remove_inline_links_to` take a predicate over targets, and `Tree::annotate_references` looks parents up by target
- `InlinesContext::wiki_display` takes a `&Target` (was a key and the written url)
- `to_graph_inlines`, `DocumentInline::to_graph_inline` and `SectionsBuilder::new` no longer take a `KeyIndex`
- `operations::references`, `operations::select_reference` and `BlockIndex::from_tree` take a `&KeyIndex`
- `rename` rewrites a wiki link only when it would stop pointing at the renamed note, writes the shortest name that still resolves (a full path stays a full path), and leaves unchanged documents out of the result (previously every linking document was rewritten with the full path)
- `rename` rewrites a `[[Name]]` link that pointed at another note and would match the new name, so it keeps pointing at that note; a `[[Name]]` link that pointed nowhere is left as is and points to the renamed note from then on
- An unresolved wiki link is written as typed in every `wiki_link_path` mode (previously `full` dropped a `.md` extension, so `[[missing.md]]` became `[[missing]]`)
- `KeyIndex::resolve_link_key` is removed; use `KeyIndex::target_key` with `Target::from_link_url`
- `delete` removes only the links that pointed at the deleted note; a `[[Name]]` link kept by hand points to another note with the same file name, if there is one

### Fixed

- `Graph::reindex_keys` and backlink cleanup no longer overflow the stack on documents with thousands of blocks in one run

## [0.26.1](https://github.com/iwe-org/iwe/compare/liwe-v0.26.0...liwe-v0.26.1) - 2026-10-08

### Changed

- `is_document_url` is false for a link to a local file that is not a document (such as `schema.yaml` or `image.png`), so such links stay an `Inline::Link` instead of becoming a reference

### Fixed

- `$referencedBy` and `$includedBy` no longer return keys for link targets that have no document, which made `$matches`, `$blocks` and `$content` panic

## [0.26.0](https://github.com/iwe-org/iwe/compare/liwe-v0.25.0...liwe-v0.26.0) - 2026-10-07

### Added

- `is_document_url` in `liwe::model` — true for a relative link that names a document, false for an external URL or a directory path (ending in `/`, or whose last segment is `.` or `..`).

### Changed

- `Reference` stores the link text as written in an `inlines` field (code spans, emphasis and the like) instead of a plain `text` string; `text()` now derives the plain form from the inlines, and `Reference::plain` builds one from a plain string. `GraphNode::new_ref` takes the inlines where it took the text, and `GraphBuilder::reference_with_text` is now `reference_with_inlines`.
- A link whose target is a directory (ends in `/`, or is `.` or `..`) is no longer turned into a reference: it stays an `Inline::Link` and is written back unchanged.

### Fixed

- Code spans and emphasis inside link text survive a round trip through the graph (previously flattened to plain words).

## [0.25.0](https://github.com/iwe-org/iwe/compare/liwe-v0.24.2...liwe-v0.25.0) - 2026-10-02

### Changed

- `Key::to_workspace_url()` replaces `Key::to_library_url()`, and `WorkspaceUrl` replaces the `LibraryUrl` type alias.

### Deprecated

- `Key::to_library_url()` and `LibraryUrl` retained as deprecated aliases.

## [0.24.2](https://github.com/iwe-org/iwe/compare/liwe-v0.24.1...liwe-v0.24.2) - 2026-09-20

### Fixed

- Documents with a long run of blocks at the same level no longer abort the process. Reading a document into the graph, rebuilding it from a tree and writing it back out all walked the run of siblings by recursion, so a flat note — a few hundred headings, paragraphs or list items in a row, with nothing nested under them — could exhaust the stack. The host got no error it could catch, only a crash.

## [0.24.1](https://github.com/iwe-org/iwe/compare/liwe-v0.24.0...liwe-v0.24.1) - 2026-09-16

Workspace version bump — no user-visible changes in this crate.

## [0.24.0](https://github.com/iwe-org/iwe/compare/liwe-v0.23.2...liwe-v0.24.0) - 2026-09-08

### Added

- `KeyOp::StartsWith` — `$key: { $startsWith: notes/ }` matches documents whose key begins with the given prefix. The operand is normalized as a key, so a trailing `.md` / `.dj` is stripped, and the test is a case-sensitive string prefix rather than a path-segment match. An empty prefix is a parse error.

### Fixed

- A malformed `$key` expression now reports the operators it accepts instead of the tautological "`$key` predicates are not allowed inside `$key`".

## [0.23.2](https://github.com/iwe-org/iwe/compare/liwe-v0.23.1...liwe-v0.23.2) - 2026-09-08

### Fixed
- `wrap_column` escapes a block marker that wrapping moves to the start of a line — list, quote and heading markers, code fences, HTML tags and a `---` or `===` left alone on a line — so a reflowed paragraph is not silently turned into another block, or dropped, on the next read

## [0.23.1](https://github.com/iwe-org/iwe/compare/liwe-v0.23.0...liwe-v0.23.1) - 2026-09-06

### Fixed
- `is_ref_url` treats any URL with a URI scheme (`tel:`, `ftp:`, `file:`, `obsidian:`, `zotero:`, …) as external instead of only `http:`, `https:` and `mailto:`, so those links no longer turn into document keys; a Windows drive letter such as `C:/notes/file.md` stays a path
- Wikilink lookup ignores case, so `[[target]]` finds `Target.md`; an exact-case match still wins, keys stay case-preserving, and `iwe normalize` keeps the full path rather than shortening a link that two keys differing only by case would both answer to
- `wrap_column` no longer discards preserved soft line breaks: with `preserve_newlines` on, each line is wrapped on its own instead of the whole paragraph being reflowed into one block
- Djot honors `preserve_newlines`: soft line breaks in a `.dj` paragraph are kept instead of always being joined into one line
- Djot honors `wrap_column`, wrapping paragraphs the same way markdown does — inline code, math and link URLs stay atomic, and list and blockquote indents are subtracted from the effective width
- `[djot.formatting]` values are range-checked on load like `[markdown.formatting]`, so an out-of-range `wrap_column` falls back to the default instead of being used as written
- Djot keeps escaped block markers escaped when writing, so a paragraph starting with `\- `, `\# `, `\> `, `1\. ` or `\|` is not silently turned into a list, heading, quote or table on the next normalize

## [0.23.0](https://github.com/iwe-org/iwe/compare/liwe-v0.22.0...liwe-v0.23.0) - 2026-08-30

### Added
- `query::QUERY_SCHEMA_DRAFTS`, `query::CURRENT_QUERY_SCHEMA_DRAFT`, `query::query_schema`, `query::current_query_schema` and `query::query_schema_uri` — the query language's JSON Schema, one entry per draft, addressed as `https://iwe.md/schemas/query/draft/<draft>/schema`
- `schema::iwe_compile_options` returns the `CompileOptions` a document schema is compiled with, and `schema::CompileOptions` is re-exported

### Changed
- `schema::compile_schema` resolves a `$ref` to any published IWE schema address from the copy built into the binary, so a document schema can reuse the query language's definitions; an unknown external `$ref` now reports that nothing is registered under that address (was "external references are not allowed")

## [0.22.0](https://github.com/iwe-org/iwe/compare/liwe-v0.21.0...liwe-v0.22.0) - 2026-08-29

### Changed
- Frontmatter fields whose names start with `_`, `#` or `@` are ordinary fields — addressable, projected, sorted, validated, and kept on writeback (previously invisible to queries and dropped on `update`)
- A `$`-prefixed segment anywhere in a field path is now an `InvalidPathSegment` parse error (was a runtime miss for filter, sort and projection, and `ReservedPrefixField` for `$set` / `$unset`)
- `prepend_frontmatter` writes every key of the mapping (was dropping reserved-prefix keys)
- Projection output names may start with `_`, `#` or `@`; only `$` is refused

### Removed
- `strip_reserved`, `is_reserved_segment` and the `query::frontmatter` module — replaced by `is_operator_segment` in `query::document`
- `ParseError::ReservedPrefixField`

## [0.21.0](https://github.com/iwe-org/iwe/compare/liwe-v0.20.1...liwe-v0.21.0) - 2026-08-29

### Added
- `parse_filter_mapping` — build a query `Filter` from an already-parsed YAML `Mapping`

### Changed
- `$set` accepts reserved-prefix keys (`$`, `_`, `.`, `#`, `@`) inside a value; the field path itself is still refused when a segment starts with one

## [0.20.1](https://github.com/iwe-org/iwe/compare/liwe-v0.20.0...liwe-v0.20.1) - 2026-08-24

Workspace version bump — no user-visible changes in this crate.

## [0.20.0](https://github.com/iwe-org/iwe/compare/liwe-v0.19.1...liwe-v0.20.0) - 2026-08-23

### Changed
- `MarkdownOptions`, `DjotOptions`, and `FormattingOptions` reject unknown fields when deserialized (previously unknown keys were silently ignored)

## [0.19.1](https://github.com/iwe-org/iwe/compare/liwe-v0.19.0...liwe-v0.19.1) - 2026-08-14

Workspace version bump — no user-visible changes in this crate.

## [0.19.0](https://github.com/iwe-org/iwe/compare/liwe-v0.18.1...liwe-v0.19.0) - 2026-08-07

Workspace version bump — no user-visible changes in this crate.

## [0.18.1](https://github.com/iwe-org/iwe/compare/liwe-v0.18.0...liwe-v0.18.1) - 2026-08-02

### Fixed
- `Key::to_rel_link_url` keeps the file name in the URL when a document links to a hub in one of its parent directories, so `a/b` linking to `a` renders `../a` (previously the URL collapsed to an empty string or a bare `..`).
- `Tree::change_key` and `Tree::remove_inline_links_to` now rewrite links inside table cells, so renaming or deleting a document updates table cells the same way it updates prose.

## [0.18.0](https://github.com/iwe-org/iwe/compare/liwe-v0.17.0...liwe-v0.18.0) - 2026-08-01

Workspace version bump — no user-visible changes in this crate.

## [0.17.0](https://github.com/iwe-org/iwe/compare/liwe-v0.16.0...liwe-v0.17.0) - 2026-07-28

### Added
- `split_raw_frontmatter` splits a leading YAML frontmatter block off markdown text, matching the parser's rules.
- `prepend_frontmatter` prepends a frontmatter mapping to a rendered document, dropping reserved keys.

## [0.16.0](https://github.com/iwe-org/iwe/compare/liwe-v0.15.0...liwe-v0.16.0) - 2026-07-26

Workspace version bump — no user-visible changes in this crate.

## [0.15.0](https://github.com/iwe-org/iwe/compare/liwe-v0.14.0...liwe-v0.15.0) - 2026-07-22

Workspace version bump — no user-visible changes in this crate.

## [0.14.0](https://github.com/iwe-org/iwe/compare/liwe-v0.13.0...liwe-v0.14.0) - 2026-07-21

### Added
- `Graph` document-index helpers: `has_key`, `refresh_ref_text`, `reindex_keys`, `rebuild_indexes`, `raw_metadata`, `get_document_references_to`, and `root_section_keys`; `DocumentReference { source_key, source_title }` names a document that links to another.
- `Tree::new_generated`, `Tree::with_line_range_generated`, and `Tree::with_new_ids` build trees with freshly-allocated node ids.
- `frontmatter_from_str`, `frontmatter_to_string`, and the `Frontmatter` type alias for parsing and rendering document frontmatter.

### Changed
- `Key` is backed by `Arc<str>` and read through `as_str()` (was a public `relative_path: Arc<String>` field), and gains string-based `Serialize` / `Deserialize`.

### Fixed
- Reading a document with an indented HTML block no longer panics; the block is dropped as before.

## [0.13.0](https://github.com/iwe-org/iwe/compare/liwe-v0.12.0...liwe-v0.13.0) - 2026-07-15

### Added
- `$size` cardinality predicate on the relational operators (`$includes`, `$includedBy`, `$references`, `$referencedBy`) — count the distinct related documents instead of testing for existence, e.g. `$includedBy: { $size: 0 }` (roots), `$referencedBy: { $size: { $gte: 5 } }` (hubs). Takes a non-negative integer or a mapping of `$eq` / `$ne` / `$gt` / `$gte` / `$lt` / `$lte` comparisons; `CountPred` / `CountCmp` are the new public types and `InclusionAnchor` / `ReferenceAnchor` gain a `size: Option<CountPred>` field.
- The frontmatter array `$size` operator now accepts count comparisons (`{ $size: { $gte: 3 } }`) in addition to an exact integer; `FieldOp::Size` carries a `CountPred` (was `u64`).
- `model::ids` — `alloc_node_id` / `alloc_line_id` back every id from a single process-global atomic counter (starting at 1), so ids are unique for the process lifetime and never re-issued; `Ids` is the handle type.
- `Tree.line_range: Option<LineRange>` — the source line range a tree node was read from, populated when a tree is collected from the graph and preserved across an export/import round-trip.
- `NodeIter::iter_id()` and `NodeIter::line_range()` — a node's id and source line range while iterating; `GraphBuilder::insert_from_iter` stores each imported node under `iter_id()` (honoring caller-provided ids instead of allocating fresh ones) and returns the accumulated `NodesMap`.

### Changed
- Relational operators in the mapping form default `maxDepth` / `maxDistance` to direct edges (was: absence meant an unbounded walk); `maxDepth: 0` / `maxDistance: 0` is the new unbounded sentinel. `match` is now optional and defaults to any document, so `InclusionAnchor::with_match(Filter::all(), ..)`-style anchors are expressible from the query language directly.
- `NodeId` and `LineId` are now `i64` (were `u64` and `usize`).
- `Tree.id` is now a mandatory `NodeId` (was `Option<NodeId>`); synthesized tree nodes receive a fresh id. `Tree::new` takes a `NodeId` in place of an `Option<NodeId>`.
- `Tree` equality is structural — it compares `node` and `children` and ignores `id` and `line_range`, so two independently built trees of the same content are equal. `Graph` equality likewise compares the per-key exported trees rather than raw arena positions.
- The arena stores nodes and lines in hash maps, so a dangling id resolves to `GraphNode::Empty` instead of panicking and deleted ids are dropped rather than recycled.
- `Graph::nodes()` is replaced by `node_count()`, `node_ids()`, and `section_ids()` — the old accessor returned the backing `Vec<GraphNode>`, which no longer exists; callers that only need a count or a set of ids avoid materializing every node.
- `Graph::get_line` and `Arena::get_line` return `&Line` (was an owned `Line`), so reading a line no longer clones its inlines on every access.

## [0.12.0](https://github.com/iwe-org/iwe/compare/liwe-v0.11.0...liwe-v0.12.0) - 2026-07-12

### Added
- `refs_text` field on `MarkdownOptions` and `DjotOptions` — a `RefsText` (`preserve` by default, or `normalize`) that controls whether a regular markdown link's text is rewritten to the linked document's title; read through `FormatOptions::refs_text()`, with `InlinesContext` and `Graph` gaining `normalize_ref_text`.
- `schema` module — document-schema validation: `compile_schema` compiles a YAML/JSON schema (frontmatter JSON Schema plus an ordered section tree with `header`, `maxTokens`, `maxDepth`, `minContains`/`maxContains`, `allSections`, `additionalSections`) into a `CompiledSchema`, and `CompiledSchema::validate` checks a `Document` and returns `Violation`s carrying a breadcrumb, hint, schema pointer, and keyword. Unknown keywords are load errors (`SchemaError`).
- `schema` validation reaches block content: the document and every section, quote, and list item carry `blocks` / `additionalBlocks` / `allBlocks` — an ordered, greedy-matched array of block schemas discriminated by `type` (`paragraph`, `bullet-list`, `ordered-list`, `code`, `quote`, `table`, `rule`, or a list of these for a disjunction), each with `text` / `lang` identity, `maxTokens`, `minContains` / `maxContains`, list `items` / `minItems` / `maxItems`, and quote/item recursion; `Document` and `Section` now carry a `blocks: Vec<Block>` field and `Crumb` gains `Block(usize)` / `Item(usize)`. An inclusion link is matched as a `paragraph`.
- `CompiledSchema::explain` renders the binding trace — which section and block bound to which schema entry, `additional` for the rest — for a `Document`. A `sections` or `blocks` array with an unreachable entry (a wildcard that is not last, or an exact duplicate of an earlier entry) is a load error.

### Changed
- A regular markdown link's text is kept as written when rendering a document; set `refs_text` to `normalize` to re-derive it from the linked document's title (previously the text was always re-derived).

## [0.11.0](https://github.com/iwe-org/iwe/compare/liwe-v0.10.0...liwe-v0.11.0) - 2026-07-10

### Added
- `Changes::merge` — fold another `Changes` into this one, deduplicating by key so a later update replaces an earlier one for the same document.
- `operations` gains the section/reference selection helpers (`sections`, `select_section`, `references`, `select_reference`, `SelectError`, `SectionRef`, `InclusionRef`) and `attach_reference` / `AttachTarget`, so all operations live in `liwe::operations` alongside `extract`, `inline`, `delete`, and `rename`.
- `search` clause on `FindOp` (`SearchSpec { lexical, fuzzy }`) — a relevance stage that restricts membership to documents matching the query and supplies the default ordering, jointly with `filter`; `search` + `sort` keeps membership from search while `sort` supplies the order. The ranking logic (`query::search::ranked` / `matched`, RRF fusion) is now a shared stage used by both `DocumentFinder` and the query engine.
- `RetrieveOptions` expansion generalized to four edge-named depths — `includes`, `included_by`, `references`, `referenced_by` (`u32`, `0` = off, `UNBOUNDED` = no limit) — replacing the `depth` / `context` / `links` fields. Inbound-reference expansion (`referenced_by`) and transitive outbound-reference expansion (`references` > 1) are now expressible; `retrieve::expand_depth` maps an `--expand` value (`0` = unbounded) to a depth.
- `format::DocumentFormat` trait (`read` / `write` / `write_skip_frontmatter`) as the format boundary, with the built-in `MarkdownFormat` and (feature-gated) `DjotFormat` implementations and a `format::format_for` constructor.
- `query::QueryScores` and `query::execute_with_scores` — the query engine now ranks a `search` clause from caller-injected per-key relevance scores instead of computing them itself, keeping the kernel free of any search index.

### Changed
- Djot support is now behind an opt-in `djot` cargo feature; `jotdown` is an optional dependency and the `djot` module compiles only when the feature is enabled. Markdown remains built in. Enable `features = ["djot"]` to read and write `.dj` documents.
- The BM25 search index left the kernel: `Graph` no longer builds or holds one, so `Graph::search`, `has_search_index`, `search_scores`, and `lexical_query_has_terms` are removed, and `Graph::from_state` / `Graph::import` no longer take a `search_language` argument. The BM25 index and the `search` scoring (`ranked` / `matched`) moved to the `diwe` crate; `query::SearchSpec` stays as the DSL type.
- `Graph::has_search_index()` reports whether the graph carries a BM25 index; running a `find` with a `search` clause against a graph without one is an execution-time error (`EvalError::SearchIndexMissing`).
- `RetrieveOptions.limit` now caps the seed set before `DocumentReader::retrieve_many` expands (it was a post-expansion cap on the number of documents returned); the post-expansion cap moves to the new `RetrieveOptions.max_documents` field. Both are `Option<usize>`, `None` / `Some(0)` = unlimited.
- `EdgeRef` moved from `retrieve` to `query::edges`.

### Removed
- The engine modules (`find`, `retrieve`, `stats`, `tokens`, `fs`, `file`) and the `.iwe/config.toml` mapping (`Configuration`, `LibraryOptions`, `CompletionOptions`, `SearchOptions`, `Command`, `ActionDefinition` and its variants, `NoteTemplate`, `load_config`) moved to the new `diwe` crate; `liwe` keeps the document kernel and the format/option types (`Format`, `FormatOptions`, `MarkdownOptions`, `DjotOptions`, `FormattingOptions`, `LinkType`, `InlineType`, `TargetType`, `Operation`) in `liwe::model::config`.
- `Graph::from_path` — the filesystem-loading constructor moved to `diwe`; build a `State` from disk and call `Graph::from_state`.

## [0.10.0](https://github.com/iwe-org/iwe/compare/liwe-v0.9.0...liwe-v0.10.0) - 2026-07-09

### Added
- `RefsPath` enum and a `refs_path` field on `MarkdownOptions` / `DjotOptions` (default `RefsPath::Relative`), surfaced through `FormatOptions::refs_path()`; `RefsPath::Absolute` renders regular links as root-absolute paths (`/dir/note.md`) instead of paths relative to the linking document.
- `Key::link_url(relative_to, refs_path)` builds a regular link's path for the given `RefsPath`, so every link-writing path shares one implementation.

### Fixed
- `Key::from_rel_link_url` resolves a regular link with a leading `/` from the library root regardless of the linking document's directory (previously a leading `/` only resolved from a document at the root), and strips a trailing `#fragment` before computing the key so `note.md#section` resolves to the same key as `note.md`.

## [0.9.0](https://github.com/iwe-org/iwe/compare/liwe-v0.8.0...liwe-v0.9.0) - 2026-07-09

### Added
- `query::block` module with the `BlockPredicate` grammar for addressing blocks inside a document: text and regex predicates, `$within` / `$contains` axes, per-type operators (`$section`, `$header`, `$paragraph`, `$item`, `$list`, `$quote`, `$code`, `$table`, `$ref`, `$hr`), `$references`, and `$and` / `$or` / `$nor` composition.
- Block-addressed projection sources: `{ $content: PREDICATE }` renders the selected blocks, `$blocks` reports each selected block as `type` / `path` / `text`, and `{ $matches: REGEX }` greps matching lines with their section paths — all evaluated through the new `query::block_eval::BlockIndex`.
- `IntoBlockPredicate` trait accepting scalar shorthands wherever a block predicate is expected.
- `FindOp::add_fields` sets an additive (`addFields`) projection; `CountOp` and `DeleteOp` implement `From<FindOp>`, reinterpreting a built find with its projection dropped.
- `project` accepts a `$`-prefixed block predicate mapping (`project: { $header: {} }`), lowering it to a `key` field and a `content` field carrying the narrowed body.
- Block update operators in the `update` document — `$replace`, `$replaceText`, `$insertBefore`, `$insertAfter`, `$append`, `$delete` — each pairing a block predicate selector with its payload and an optional `expect` guard, validated and applied atomically; represented by `BlockUpdate`, `BlockUpdateOp`, and `Expect` on `Update::block_ops`.
- Unit block operators act on their target as selected: a `$header` node covers its heading line alone (`$delete` dissolves the section, a heading `$replace` retitles it) while a `$section` covers the whole tree.
- `UpdateOp` and `DeleteOp` carry an optional `expect` guard asserting the number of matched documents; on violation nothing is written and the error lists each matched document.
- `$content` filter operator (`Filter::Content`) matches documents holding at least one block satisfying a block predicate; it composes with every other filter clause.
- `query::strict_guard_violations` names the mutating applications that lack an `expect` guard.

### Changed
- `query::execute` returns `Result<Outcome, block_update::EvalError>` (was `Outcome`) so a failed block update reports its validation error instead of writing; `find`, `count`, and `delete` always return `Ok`.
- `Update` carries `block_ops: Vec<BlockUpdate>` alongside the frontmatter `operators`.
- `Projection` carries a `base: ProjectionBase` (`Empty` / `Frontmatter` / `Document`) in place of `mode: ProjectionMode`, so `FindOp::project` is a plain `Projection` (was `Option<Projection>`); `Projection::document_fields()` replaces `Projection::default_for_find()`.
- `ProjectionContext` is constructed with `ProjectionContext::new(graph, key)` (was a public struct literal).

### Fixed
- A mis-typed `project` mapping now reports a parse error instead of being silently read as a comma list of frontmatter field names and yielding `null`.

### Removed
- `query::prelude` module (with its `WithFilter` trait) — the Rust builder functions moved into the test suite; construct `Operation`, `FindOp`, and `Filter` directly.
- `query::project::apply_projection_or_default` — `apply_projection` covers the no-projection case.

## [0.8.0](https://github.com/iwe-org/iwe/compare/liwe-v0.7.0...liwe-v0.8.0) - 2026-07-07

### Added
- `search::Bm25Index` plus `Graph::search` and `Graph::search_scores` provide BM25 full-text ranking over document title and body; the index is built and kept in sync by the ingestion pipeline (`insert_document` / `update_document` / `remove_document`).
- `Graph::to_plain_text` renders a document to plain text (markup stripped, link display text kept, code and table cells included); `Node::plain_text` now also covers table cells.
- `[search]` configuration table with a `language` field (one of 17 stemming languages, default `english`), exposed through `Configuration::search_language`.
- `search::rrf_weight` and `search::RRF_K` for Reciprocal Rank Fusion of ranked result lists.
- `Graph::lexical_query_has_terms` (backed by `Bm25Index::has_query_terms`) reports whether a lexical query keeps any searchable terms after stop-word removal and stemming.

### Changed
- `Graph::from_state` and `Graph::from_path` take an extra `Option<Language>` argument that enables search indexing when set (`None` skips it); `Graph::import` is unchanged and keeps indexing off.
- `FindOptions` carries separate `fuzzy` and `lexical` query fields (was a single `query`); when both are set the finder fuses the two rankings with Reciprocal Rank Fusion.

## [0.7.0](https://github.com/iwe-org/iwe/compare/liwe-v0.6.1...liwe-v0.7.0) - 2026-07-03

### Added
- `tokens` module (`count_tokens`, `truncate_to_tokens`) backed by `tiktoken-rs`.
- `RetrieveOptions` gains `limit`, `max_tokens`, `max_document_tokens`; `FindOptions` gains `max_tokens`, `max_document_tokens`; `RetrieveOutput` / `FindOutput` gain a `truncation` summary.

### Removed
- `RetrieveOptions::no_content` field — removed; `DocumentReader` always populates `content`.

## [0.6.1](https://github.com/iwe-org/iwe/compare/liwe-v0.6.0...liwe-v0.6.1) - 2026-07-03

### Fixed

- `DocumentInline::key_range` now returns the target range for wiki links (`[[target]]` and `[[target|label]]`); it previously assumed `[text](url)` syntax and returned an empty range at the wrong offset.
- The markdown reader now offsets line positions by the stripped empty frontmatter (`---` / `---`), so block and inline ranges point at the original document lines instead of being two lines too low.
- Sorting a field that mixes value types (e.g. some documents with `priority: 3` and others with `priority: high`) now produces a stable, deterministic order: values are grouped by type before being compared, so cross-type pairs no longer collapse to "equal" and scramble the result.
- Numeric filters compare integers exactly instead of routing everything through 64-bit floats, so large whole numbers past 2^53 (like `id: 9007199254740993`) are no longer treated as equal to their neighbours.
- A `not-a-number` filter target (`.nan`) no longer compares as equal to every number, so range operators like `$gte: .nan` match nothing instead of matching everything.
- Datetime detection in query filters no longer crashes on a value with multibyte characters in the timezone tail (for example `2026-04-26T10:30:00+0é9`).
- Code blocks whose content contains a run of the fence token are now written with a longer fence, so the block no longer terminates early and leaks its content into the surrounding text.
- A paragraph that starts with an escaped `\*` keeps its backslash when written, so it is not re-parsed as a bullet list on the next pass.
- A document key strips only one file extension, so a file named `note.md.md` maps to the key `note.md` instead of collapsing onto `note` and being duplicated on write.
- Deleting a table node now releases its header and row lines back to the arena; repeatedly re-parsing a document that contains a table no longer leaks those line slots and grows memory without bound.

## [0.6.0](https://github.com/iwe-org/iwe/compare/liwe-v0.5.0...liwe-v0.6.0) - 2026-06-27

### Added
- `FormattingOptions` gains a `preserve_newlines` field (default `false`); when enabled, a soft line break inside a paragraph is read as `DocumentInline::SoftBreak` and written back as a plain newline instead of being collapsed into a space, so the source line layout survives normalization.

### Changed
- `Inline::Math` now carries a `MathType` (`Inline::Math(MathType, String)`), distinguishing inline from display math.

### Fixed
- The djot writer now leaves a blank line before a nested list or any second block inside a list item, so list items with sub-lists or extra paragraphs round-trip instead of collapsing into the item's first line.
- The djot reader no longer panics on a document that contains a reference link definition or a definition list; the orphaned text is dropped instead of crashing the parser.
- A hard line break now becomes a space when line breaks aren't preserved, instead of running the words on either side together.
- Djot task list items (`- [ ]` / `- [x]`) round-trip instead of having the checkbox escaped and the item text split onto a separate line.
- Djot display math (`$$`) is no longer written back as inline math (`$`).
- Djot autolinks (`<url>`) round-trip instead of being expanded to a full `[url](url)` link.

## [0.5.0](https://github.com/iwe-org/iwe/compare/liwe-v0.4.0...liwe-v0.5.0) - 2026-06-23

### Added
- `FormatOptions` (`Markdown(MarkdownOptions)` | `Djot(DjotOptions)`) bundles the document format with its formatting options; it is what the graph reads and writes through. `Graph::new_with_options`, `from_state`, `from_path`, and `import` accept `impl Into<FormatOptions>`. `DjotReader`/`DjotWriter` parse and serialize [djot](https://djot.net/) documents so the graph round-trips a `.dj` document back to djot, and `Configuration` gains a top-level `format` selector, a `djot: DjotOptions` table, and `Configuration::format_options()`.
- `Inline` and `DocumentInline` gain `Span`, `Mark`, `Insert`, `Delete`, and `Symbol` variants, and an `inline::Attributes` type, so djot's bracketed attribute spans, highlight/insert/delete marks, and symbols round-trip losslessly through the graph.

### Changed
- `NodeIter::to_text(parent, &FormatOptions)` replaces the markdown-specific `to_markdown`, serializing to whichever format the `FormatOptions` carries.
- `Key::to_path` and the `fs` discovery and write helpers (`walk_md_paths`, `new_for_path`, `write_file`, `write_store_at_path`) now take a `Format` so document files use the configured extension (`.md` or `.dj`).

### Fixed
- Updating or removing a document now reclaims the graph nodes, lines, and reference-index entries that belonged to its previous version, so a long-lived `Graph` no longer grows without bound as the same documents are edited over and over.

## [0.4.0](https://github.com/iwe-org/iwe/compare/liwe-v0.3.2...liwe-v0.4.0) - 2026-06-22

### Fixed
- `MarkdownReader` now normalizes Windows line endings before parsing, so documents with `\r\n` line endings keep their frontmatter and report correct positions (previously frontmatter was dropped and positions drifted one column per line).
- The Markdown writer now re-escapes special characters in text, so escaped literals such as `\*text\*`, a leading `\#`, `\[label\](url)`, and `1\.` survive normalization instead of turning back into emphasis, headings, links, or list markers; inline code containing a backtick is fenced with enough backticks to render intact, and a list item written as an escaped `\[ \]` is no longer mistaken for a task checkbox.

## [0.3.2](https://github.com/iwe-org/iwe/compare/liwe-v0.3.1...liwe-v0.3.2) - 2026-06-05

### Fixed
- `MarkdownReader` parsing of large documents no longer runs in quadratic time; source offsets are mapped to line/column positions with a binary search over the line table and a single UTF-16 count per endpoint, instead of rescanning every preceding line for each inline element.

## [0.3.1](https://github.com/iwe-org/iwe/compare/liwe-v0.3.0...liwe-v0.3.1) - 2026-06-03

Workspace version bump — no user-visible changes in this crate.

## [0.3.0](https://github.com/iwe-org/iwe/compare/liwe-v0.2.0...liwe-v0.3.0) - 2026-06-02

### Added
- `Node::Item(Option<bool>, Inlines)` represents a list item as a first-class node carrying task-checkbox state (`- [ ]` → `Some(false)`, `- [x]`/`- [X]` → `Some(true)`, plain item → `None`); checkboxes are detected when the tree is collected and re-emitted (normalized to lowercase `[x]`) when rendering markdown.
- `Reference.url: String` carries the wiki link target exactly as written, and `Reference.display_url: Option<String>` holds the pre-resolved wiki display URL, both populated when the tree is collected so markdown rendering is self-contained.
- `MarkdownOptions.wiki_link_path: WikiLinkPath` (`Full` | `Short` | `Preserve`, default `Preserve`) controls how the path inside a wiki link is rendered: `Preserve` keeps `Reference.url` as written, `Full` uses the target's full key path, and `Short` uses the shortest unambiguous suffix. `Graph::wiki_display(&self, &Key, &str) -> String` applies the setting, exposed to the inline-resolution pass through `InlinesContext::wiki_display` (replacing `InlinesContext::shorten_wiki`). `KeyIndex::wiki_target(&self, &Key, WikiLinkPath) -> String` computes the form for newly created links.

### Changed
- The markdown model types moved out of the now-removed `model::graph` module: `GraphInline`/`GraphInlines` became `Inline`/`Inlines` in `model::inline`, and `GraphBlock` became `Block` in `model::writer` (`Blocks` and the `blocks_to_markdown*` helpers move with it). `NodeIter` and `NodePointer` move to `model::node_iter` and `model::node_pointer`, and `TreeIter` to `model::tree_iter`.
- `Projector::project`, `NodeIter::to_markdown` / `to_markdown_skip_frontmatter`, and `Graph::to_markdown` / `to_markdown_skip_frontmatter` no longer take a `KeyIndex` and render markdown purely from the collected tree; the `*_indexed` `NodeIter` variants are removed. Wiki links are resolved to their display form (per `wiki_link_path`) when the tree is collected (was at render time) and the result is carried on `Reference.display_url`.

### Fixed
- Wiki link shortening no longer shortens a target absent from the document set onto an unrelated document that shares its file name (previously a suffix matching zero keys was accepted, so a link could be rewritten to a shorter form resolving elsewhere); the shortened form now resolves only to the exact target it was derived from, otherwise the full path is kept.
## [0.2.0](https://github.com/iwe-org/iwe/compare/liwe-v0.1.10...liwe-v0.2.0) - 2026-06-02

### Added
- `markdown.formatting.ordered_list_content_indent: Option<usize>` and `markdown.formatting.bullet_list_content_indent: Option<usize>` set the minimum column where list item content and continuation lines start (accepts `2`–`4`; other values are ignored). When unset, content aligns one space after the marker as before; set to `4` for MkDocs-style alignment (`1.  item` / `-   item` with 4-space continuation). The natural marker width is always respected. `FormattingOptions` gains the `ordered_list_content_indent()` / `bullet_list_content_indent()` getters.

### Fixed
- List rendering now treats a list as loose when any item contains a block requiring blank-line separation (code block, table, blockquote, horizontal rule), inserting a blank line between items, so a following item is no longer glued directly under the preceding item's block (previously only multi-paragraph items triggered loose rendering)
- Wiki links (`[[name]]`) now resolve by path-suffix across the whole document set instead of relative to the linking file's directory: a bare name matches any document with that basename, and a partial path (`[[folder/name]]`) matches any document whose path ends with those segments, with ambiguity resolved deterministically (fewest path segments, then lexicographic). Markdown link resolution is unchanged, and wiki link backlink edges are keyed by the resolved target.

### Changed
- Wiki link references are now stored fully resolved in the graph — resolved to their canonical `Key` when the document is built, the same way markdown links are — so reference and inclusion edges carry the resolved target and no longer need to be re-resolved at query time. The shortest path-suffix form is computed only when rendering markdown (document content and completion).
- `Graph` caches a `KeyIndex` built from its keys and exposes it via `Graph::key_index(&self) -> &KeyIndex` (previously this method built and returned an owned index per call); the cache is kept in sync as documents are added and removed.
- `KeyIndex` gains `insert`, `remove`, and `resolve_link_key`, and derives `Clone`/`Default`; wiki links are rendered/normalized as the shortest path-suffix that uniquely identifies the target via `KeyIndex::shorten_wiki`. `NodeIter::to_markdown_indexed` / `to_markdown_skip_frontmatter_indexed` and `Projector::project` take an optional `KeyIndex`.
- `to_graph_inlines`, `DocumentInline::to_graph_inline`, and `SectionsBuilder::new` take a `&KeyIndex` and resolve each reference to its canonical `Key` as the document is built (markdown links relative to the document, wiki links by path-suffix), so the graph no longer stores the raw as-written wiki target.
## [0.1.10](https://github.com/iwe-org/iwe/compare/liwe-v0.1.9...liwe-v0.1.10) - 2026-05-30

### Fixed

- `DocumentBlock::child_inlines` now returns the inlines of table header and body cells, so `Document::link_at`/`Parser::url_at` resolve links inside table cells (previously returned nothing for tables).
- `MarkdownReader::read` appends a trailing newline to input that lacks one before parsing, so the last block's `LineRange` covers its final line; a multi-line block (such as a table) at the end of a newline-less document previously had its last line excluded from the range.
- `InlineRange` character offsets are now UTF-16 code units instead of Unicode scalar counts, matching LSP position semantics; `Document::link_at` and `DocumentInline::key_range` were previously off by one column per preceding astral-plane character (such as an emoji).
- Fragment-only links like `[text](#header)` no longer produce `[text](.md#header)` when `refs_extension` is set
- Ordered list items use single space after marker (`1. item` instead of `1.  item`)
- Tables no longer produce extra trailing blank line
- Code blocks, tables, blockquotes, and horizontal rules inside a list item are now separated from an adjacent block by a blank line (previously rendered with no separator, e.g. a fenced code block glued directly under the item text)
- `walk_md_paths` joins relative path components with `/` so document keys use forward-slash separators on all platforms (previously preserved Windows backslashes, leaving nested-document keys unmatchable against URI-derived keys)

## [0.1.9](https://github.com/iwe-org/iwe/compare/liwe-v0.1.8...liwe-v0.1.9) - 2026-05-27

### Fixed

- `InlineRange` character positions now use character offsets instead of byte offsets, fixing `link_at`/`url_at` position lookups in documents containing multi-byte characters
- `line_starts` now counts actual `\n` byte positions instead of using `str::lines().len() + 1`, fixing line offset calculations for `\r\n` line endings

## [0.1.8](https://github.com/iwe-org/iwe/compare/liwe-v0.1.7...liwe-v0.1.8) - 2026-05-23

### Added

- `markdown.formatting.wrap_column: Option<usize>` — wraps `Para`/`Plain` blocks emitted by `Graph::to_markdown` at word boundaries; inline code, wiki links, math, and link/image URLs stay atomic while inline-link / image text wraps at spaces. List and blockquote indents are subtracted from the effective width via the new `GraphBlock::to_markdown_indented` API.
- `markdown.formatting.preserve_line_breaks: Option<bool>` — when `true`, `MarkdownEventsReader` preserves hard line breaks (`  \n`, `\\\n`) instead of dropping them, emitting them in the configured `line_break_style` on output.
- `markdown.formatting.line_break_style: Option<LineBreakStyle>` (default `Backslash`) with variants `Backslash`, `Spaces` — controls how `GraphInline::LineBreak` is rendered. `FormattingOptions::line_break_marker()` exposes the configured marker string.
- `GraphBlock::to_markdown_indented`, `blocks_to_markdown_and_indented`, and `blocks_to_markdown_sparce_indented` — indent-aware variants used internally to thread list/blockquote prefix width into paragraph wrap calculations.

## [0.1.7](https://github.com/iwe-org/iwe/compare/liwe-v0.1.6...liwe-v0.1.7) - 2026-05-20

### Added

- `CompletionOptions::trigger_characters: Option<Vec<String>>` field on the configuration model.

## [0.1.6](https://github.com/iwe-org/iwe/compare/liwe-v0.1.5...liwe-v0.1.6) - 2026-05-17

Workspace version bump — no user-visible changes in this crate.

## [0.1.5](https://github.com/iwe-org/iwe/compare/liwe-v0.1.4...liwe-v0.1.5) - 2026-05-16

### Fixed

- `append_refs_extension` no longer adds the configured `refs_extension` to link URLs that already carry a file extension (`.pdf`, `.html`, `.txt`, …), so serialization preserves links to non-markdown assets instead of mangling `foo.html` into `foo.html.md`

## [0.1.4](https://github.com/iwe-org/iwe/compare/liwe-v0.1.3...liwe-v0.1.4) - 2026-05-15

### Fixed

- `normalize_url` splits the URL on `#` before stripping `refs_extension`, and link emission re-attaches `refs_extension` to the path portion (before the fragment) instead of to the end of the URL, so links containing a fragment anchor round-trip correctly

## [0.1.3](https://github.com/iwe-org/iwe/compare/liwe-v0.1.2...liwe-v0.1.3) - 2026-05-05

Workspace version bump — no user-visible changes in this crate.

## [0.1.2](https://github.com/iwe-org/iwe/compare/liwe-v0.1.1...liwe-v0.1.2) - 2026-05-04

### Changed

- Filter parser allows mixing bare field keys with document-level operators (`$and`, `$or`, `$nor`, `$key`, `$includes`, `$includedBy`, `$references`, `$referencedBy`) at document-matching positions (filter root, branches of `$and`/`$or`/`$nor`, graph-anchor `match` clauses); they combine via implicit AND (was rejected with `cannot mix operator keys ($...) and bare keys`). Mixing inside a field-value mapping (e.g. `author: { $eq: alice, name: alice }`) and inside a field-level `$not` body remains rejected.
- `MixedDollarAndBare` error message names the offending position ("inside a field-value mapping at '<path>'") and suggests the fix.

### Removed

- Top-level `$not` operator. `$not` is now field-level only (matching MongoDB), e.g. `priority: { $not: { $gt: 5 } }`. For document-level negation use `$nor: [filter]`. The `Filter::Not` AST variant is removed; internal callers that previously constructed `Filter::Not(Box::new(inner))` now use `Filter::Nor(vec![inner])` (semantically identical). The `not()` constructor in `query::prelude` is removed; use `nor(vec![filter])` instead.

## [0.1.1](https://github.com/iwe-org/iwe/compare/liwe-v0.1.0...liwe-v0.1.1) - 2026-05-03

### Added

- `liwe::schema` module — `FieldSchema`, `TypeCount`, `ValueCount`, `Coverage` types plus `infer_schema` for frontmatter type/coverage analysis ([#274](https://github.com/iwe-org/iwe/pull/274))
- `YamlType` derives `Hash` and implements `Display`

### Changed

- `Graph::from_state` now takes `&State` instead of `State` (caller no longer transfers ownership of the parsed state)

## [0.1.0](https://github.com/iwe-org/iwe/compare/liwe-v0.0.70...liwe-v0.1.0) - 2026-05-01

### Added

- Query language engine over frontmatter — filter, project, sort, limit, update with `$eq`, `$ne`, `$gt`, `$gte`, `$lt`, `$lte`, `$in`, `$nin`, `$exists`, `$and`, `$or`, `$not`, `$regex`, plus update operators `$set` and `$unset`
- Graph filter operators for cross-document selection — `$includes`, `$includedBy`, `$references`, `$referencedBy`, each supporting bounded depth/distance
- Graph `walk` traversal module for bounded ancestor/descendant iteration
- Reserved frontmatter prefixes (`_`, `$`, `.`, `#`, `@`) — engine-only namespaces, invisible to user-facing queries and stripped from `update` writeback
- `EdgeRef { key, title, sectionPath }` — single canonical shape for inclusion / reference edges in `retrieve` and `find` output
- `RetrieveOptions.children: bool` — controls whether `DocumentOutput.includes` is populated, independently of `no_content`

### Changed

- `find`, `retrieve`, and `stats` rewritten on top of the query engine
- `FindResult` is now a `serde_yaml::Mapping` with system fields (`key`, `title`, `includedBy`) merged with user frontmatter at the top level; the nested `frontmatter` field and the four count fields are removed
- `ChildDocumentInfo`, `ParentDocumentInfo`, `BacklinkInfo` retired in favor of `EdgeRef`; `get_child_documents` now computes `section_path`
- `RetrieveOptions.no_content` only controls content blanking; child edges require `children: true`

### Removed

- Legacy `selector` module — superseded by `query`

## [0.0.70](https://github.com/iwe-org/iwe/compare/liwe-v0.0.69...liwe-v0.0.70) - 2026-04-25

### Added

- Add --in structural set selector across read commands ([#269](https://github.com/iwe-org/iwe/pull/269))
- Add time format in addition to date format ([#268](https://github.com/iwe-org/iwe/pull/268))

### Other

- Update readme

## [0.0.69](https://github.com/iwe-org/iwe/compare/liwe-v0.0.68...liwe-v0.0.69) - 2026-04-23

### Added

- Custom Markdown formatting ([#266](https://github.com/iwe-org/iwe/pull/266))

### Fixed

- Relative parent path normalization ([#264](https://github.com/iwe-org/iwe/pull/264))

## [0.0.68](https://github.com/iwe-org/iwe/compare/liwe-v0.0.67...liwe-v0.0.68) - 2026-04-22

### Added

- Add min prefix length for completions ([#262](https://github.com/iwe-org/iwe/pull/262))

### Fixed

- Relative inline links ([#263](https://github.com/iwe-org/iwe/pull/263))
- Index links inside the tables ([#255](https://github.com/iwe-org/iwe/pull/255))

## [0.0.66](https://github.com/iwe-org/iwe/compare/liwe-v0.0.65...liwe-v0.0.66) - 2026-04-04

### Added

- List broken links in the stats command output  ([#252](https://github.com/iwe-org/iwe/pull/252))
- Go to definition for external URL's ([#247](https://github.com/iwe-org/iwe/pull/247))

## [0.0.65](https://github.com/iwe-org/iwe/compare/liwe-v0.0.64...liwe-v0.0.65) - 2026-03-28

### Added

- Local dates and time components in the templates ([#245](https://github.com/iwe-org/iwe/pull/245))

## [0.0.64](https://github.com/iwe-org/iwe/compare/liwe-v0.0.63...liwe-v0.0.64) - 2026-03-25

### Added

- Add LSP folding ranges ([#235](https://github.com/iwe-org/iwe/pull/235))

## [0.0.63](https://github.com/iwe-org/iwe/compare/liwe-v0.0.62...liwe-v0.0.63) - 2026-03-20

### Added

- Search by document title, parent document titles and the document key instead of document path ([#231](https://github.com/iwe-org/iwe/pull/231))

### Other

- Removing unwarp's for stability and code style improvements ([#229](https://github.com/iwe-org/iwe/pull/229))

## [0.0.62](https://github.com/iwe-org/iwe/compare/liwe-v0.0.61...liwe-v0.0.62) - 2026-03-19

### Added

- CLI commands for graph transformations ([#227](https://github.com/iwe-org/iwe/pull/227))

### Fixed

- Ignore hidden files and directories ([#225](https://github.com/iwe-org/iwe/pull/225))

### Other

- release v0.0.61 ([#224](https://github.com/iwe-org/iwe/pull/224))

## [0.0.61](https://github.com/iwe-org/iwe/compare/liwe-v0.0.60...liwe-v0.0.61) - 2026-03-16

### Fixed

- Ignore hidden files and directories ([#225](https://github.com/iwe-org/iwe/pull/225))

## [0.0.60](https://github.com/iwe-org/iwe/compare/liwe-v0.0.59...liwe-v0.0.60) - 2026-01-14

### Added

- Preview linked note with LSP hover ([#207](https://github.com/iwe-org/iwe/pull/207))

## [0.0.59](https://github.com/iwe-org/iwe/compare/liwe-v0.0.58...liwe-v0.0.59) - 2026-01-10

### Added

- Align table columns width ([#203](https://github.com/iwe-org/iwe/pull/203))

### Fixed

- Honor soft break ([#204](https://github.com/iwe-org/iwe/pull/204))

## [0.0.58](https://github.com/iwe-org/iwe/compare/liwe-v0.0.57...liwe-v0.0.58) - 2026-01-10

### Added

- `iwe new` command ([#201](https://github.com/iwe-org/iwe/pull/201))

## [0.0.57](https://github.com/iwe-org/iwe/compare/liwe-v0.0.56...liwe-v0.0.57) - 2025-12-09

### Added

- Add wiki style links completion ([#199](https://github.com/iwe-org/iwe/pull/199))

### Other

- Move functionality search from library to server ([#188](https://github.com/iwe-org/iwe/pull/188))

## [0.0.56](https://github.com/iwe-org/iwe/compare/liwe-v0.0.55...liwe-v0.0.56) - 2025-11-11

### Fixed

- Rename operation should keep the title of the link ([#184](https://github.com/iwe-org/iwe/pull/184))

### Other

- Lint fixes ([#182](https://github.com/iwe-org/iwe/pull/182))

## [0.0.54](https://github.com/iwe-org/iwe/compare/liwe-v0.0.53...liwe-v0.0.54) - 2025-10-17

### Added

- Remove files from the index on delete ([#170](https://github.com/iwe-org/iwe/pull/170))

## [0.0.49](https://github.com/iwe-org/iwe/compare/liwe-v0.0.48...liwe-v0.0.49) - 2025-10-13

### Added

- Link the word under cursor ([#160](https://github.com/iwe-org/iwe/pull/160))

## [0.0.48](https://github.com/iwe-org/iwe/compare/liwe-v0.0.47...liwe-v0.0.48) - 2025-10-05

### Fixed

- Use default config if config doesn't exits ([#158](https://github.com/iwe-org/iwe/pull/158))

## [0.0.46](https://github.com/iwe-org/iwe/compare/liwe-v0.0.45...liwe-v0.0.46) - 2025-09-20

### Added

- Extract all config support ([#151](https://github.com/iwe-org/iwe/pull/151))
- Extract code action config ([#149](https://github.com/iwe-org/iwe/pull/149))

## [0.0.45](https://github.com/iwe-org/iwe/compare/liwe-v0.0.44...liwe-v0.0.45) - 2025-09-13

### Added

- Add Inline code action config with optional removal of the inlined file and references to it ([#145](https://github.com/iwe-org/iwe/pull/145))

### Fixed

- Panic when a key is not found during code action lookup ([#146](https://github.com/iwe-org/iwe/pull/146))

## [0.0.44](https://github.com/iwe-org/iwe/compare/liwe-v0.0.43...liwe-v0.0.44) - 2025-09-07

### Added

- Honor .gitignore files ([#141](https://github.com/iwe-org/iwe/pull/141))
- Delete note updating all references ([#140](https://github.com/iwe-org/iwe/pull/140))
- Add sort code action for lists sorting ([#139](https://github.com/iwe-org/iwe/pull/139))
- Include/exclude headers structure in DOT exports ([#120](https://github.com/iwe-org/iwe/pull/120))

## [0.0.43](https://github.com/iwe-org/iwe/compare/liwe-v0.0.42...liwe-v0.0.43) - 2025-09-05

### Added

- Add --verbose flag for CLI and more debug logs ([#137](https://github.com/iwe-org/iwe/pull/137))

## [0.0.42](https://github.com/iwe-org/iwe/compare/liwe-v0.0.41...liwe-v0.0.42) - 2025-09-04

### Fixed

- Inlay hints request for non existent file crashes the server ([#135](https://github.com/iwe-org/iwe/pull/135))

## [0.0.41](https://github.com/iwe-org/iwe/compare/liwe-v0.0.40...liwe-v0.0.41) - 2025-09-01

### Fixed

- Do not remove extensions from local links ([#132](https://github.com/iwe-org/iwe/pull/132))

## [0.0.40](https://github.com/iwe-org/iwe/compare/liwe-v0.0.39...liwe-v0.0.40) - 2025-08-31

### Added

- Customizable "Attach" code action for documents linking ([#128](https://github.com/iwe-org/iwe/pull/128))

## [0.0.39](https://github.com/iwe-org/iwe/compare/liwe-v0.0.38...liwe-v0.0.39) - 2025-08-28

### Fixed

- Code action should not remove YAML metadata ([#127](https://github.com/iwe-org/iwe/pull/127))

## [0.0.38](https://github.com/iwe-org/iwe/compare/liwe-v0.0.37...liwe-v0.0.38) - 2025-08-28

### Fixed

- Inline links extension formatting bug fix ([#123](https://github.com/iwe-org/iwe/pull/123))

## [0.0.37](https://github.com/iwe-org/iwe/compare/liwe-v0.0.36...liwe-v0.0.37) - 2025-08-27

### Added

- Include/exclude headers structure in DOT exports ([#120](https://github.com/iwe-org/iwe/pull/120))

### Fixed

- Ignore non alphanumeric chars in search ([#119](https://github.com/iwe-org/iwe/pull/119))

## [0.0.36](https://github.com/iwe-org/iwe/compare/liwe-v0.0.35...liwe-v0.0.36) - 2025-08-24

### Added

- Backlinks inlay hints ([#117](https://github.com/iwe-org/iwe/pull/117))

## [0.0.35](https://github.com/iwe-org/iwe/compare/liwe-v0.0.34...liwe-v0.0.35) - 2025-08-21

### Added

- DOT styles ([#114](https://github.com/iwe-org/iwe/pull/114))

## [0.0.34](https://github.com/iwe-org/iwe/compare/liwe-v0.0.33...liwe-v0.0.34) - 2025-08-18

### Added

- Graphviz DOT format export support ([#109](https://github.com/iwe-org/iwe/pull/109))

## [0.0.33](https://github.com/iwe-org/iwe/compare/liwe-v0.0.32...liwe-v0.0.33) - 2025-06-07

### Fixed

- Fix panic in case of quote in list item ([#105](https://github.com/iwe-org/iwe/pull/105))

## [0.0.31](https://github.com/iwe-org/iwe/compare/liwe-v0.0.30...liwe-v0.0.31) - 2025-04-06

### Added

- Triggering LLM queries using LSP completions ([#97](https://github.com/iwe-org/iwe/pull/97))

## [0.0.29](https://github.com/iwe-org/iwe/compare/liwe-v0.0.28...liwe-v0.0.29) - 2025-03-29

### Fixed

- List item with dual dash "- -" causing panic ([#92](https://github.com/iwe-org/iwe/pull/92))

## [0.0.28](https://github.com/iwe-org/iwe/compare/liwe-v0.0.27...liwe-v0.0.28) - 2025-03-30

### Added

- Custom LLM code actions support for context aware updates ([#90](https://github.com/iwe-org/iwe/pull/90))

## [0.0.27](https://github.com/iwe-org/iwe/compare/liwe-v0.0.26...liwe-v0.0.27) - 2025-03-08

### Added

- Tables support ([#77](https://github.com/iwe-org/iwe/pull/77))

## [0.0.26](https://github.com/iwe-org/iwe/compare/liwe-v0.0.25...liwe-v0.0.26) - 2025-02-25

### Fixed

- Use relative paths in code actions ([#73](https://github.com/iwe-org/iwe/pull/73))

## [0.0.25](https://github.com/iwe-org/iwe/compare/liwe-v0.0.24...liwe-v0.0.25) - 2025-02-24

### Added

- Sub-directories support ([#71](https://github.com/iwe-org/iwe/pull/71))

## [0.0.22](https://github.com/iwe-org/iwe/compare/liwe-v0.0.21...liwe-v0.0.22) - 2025-02-17

### Added

- Better search results ([#61](https://github.com/iwe-org/iwe/pull/61))

## [0.0.21](https://github.com/iwe-org/iwe/compare/liwe-v0.0.20...liwe-v0.0.21) - 2025-02-17

### Added

- better search results (#61)

## [0.0.20](https://github.com/iwe-org/iwe/compare/liwe-v0.0.19...liwe-v0.0.20) - 2025-02-17

### Added

- LSP search with fuzzy matching and page-rank (#56)

## [0.0.19](https://github.com/iwe-org/iwe/compare/liwe-v0.0.18...liwe-v0.0.19) - 2025-02-16

### Added

- wiki links support (#52)
