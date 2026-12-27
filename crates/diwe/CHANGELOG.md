# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.41.1](https://github.com/iwe-org/iwe/compare/diwe-v0.41.0...diwe-v0.41.1) - 2026-12-27

### Fixed
- `DocumentOutput` edge lists `includes`, `included_by` and `referenced_by` hold one `EdgeRef` per document and distinct `section_path`, sorted by key and then by path (previously one per document, with an arbitrary section)

## [0.41.0](https://github.com/iwe-org/iwe/compare/diwe-v0.40.0...diwe-v0.41.0) - 2026-12-24

### Added
- `Configuration::template_dates` formats today and now for keys and content with the configured formats and locales

### Changed
- `Configuration` `commands`, `actions`, `templates` and `schemas` are `BTreeMap` (were `HashMap`), and `SchemaBindings::compile` takes `&BTreeMap`

## [0.40.0](https://github.com/iwe-org/iwe/compare/diwe-v0.39.1...diwe-v0.40.0) - 2026-12-20

### Added
- `Bm25Index::build_from` builds the index from items and a function that renders each one's text, without holding every text at once

### Changed
- The BM25 index stores each document's term counts instead of every word, taking about a third less memory on real notes, and builds faster in one pass
- `similar_to`, `self_score` and `score_between` scores can differ in the last digits from floating-point rounding; `search` results are unchanged
- `stats` reads line and word counts from the graph's source summary

### Fixed
- `broken_anchors` matches markdown link fragments against GitHub heading ids, with `-1`, `-2` suffixes on repeated headings, or against the heading text; wiki link fragments are matched by heading text. Same-note `[text](#anchor)` links are now checked

## [0.39.1](https://github.com/iwe-org/iwe/compare/diwe-v0.39.0...diwe-v0.39.1) - 2026-12-15

Workspace version bump — no user-visible changes in this crate.

## [0.39.0](https://github.com/iwe-org/iwe/compare/diwe-v0.38.0...diwe-v0.39.0) - 2026-12-13

### Changed
- Minimum supported Rust version is now 1.100 (previously 1.82)

## [0.38.0](https://github.com/iwe-org/iwe/compare/diwe-v0.37.0...diwe-v0.38.0) - 2026-12-06

### Added
- `broken_anchors` function, `BrokenAnchor` type and `broken_anchors` / `broken_anchor_count` fields on `GraphStatistics`

## [0.37.0](https://github.com/iwe-org/iwe/compare/diwe-v0.36.1...diwe-v0.37.0) - 2026-12-01

Workspace version bump — no user-visible changes in this crate.

## [0.36.1](https://github.com/iwe-org/iwe/compare/diwe-v0.36.0...diwe-v0.36.1) - 2026-11-29

### Added
- `path_crosses_symlink` to check whether a path inside the workspace goes through a symlink

### Changed
- `workspace_document_path` refuses paths that go through a symlink below the workspace root (previously it returned them)

## [0.36.0](https://github.com/iwe-org/iwe/compare/diwe-v0.35.1...diwe-v0.36.0) - 2026-11-27

Workspace version bump — no user-visible changes in this crate.

## [0.35.1](https://github.com/iwe-org/iwe/compare/diwe-v0.35.0...diwe-v0.35.1) - 2026-11-24

### Changed
- `Configuration::default()` is at the current config version (previously version 1, so a config written from it was migrated on the next load)
- `load_config` warns and keeps the migrated settings in memory when the config file can't be updated (previously it returned an error)

## [0.35.0](https://github.com/iwe-org/iwe/compare/diwe-v0.34.0...diwe-v0.35.0) - 2026-11-21

### Fixed
- `Bm25Index` indexes every single Chinese, Japanese and Korean character alongside character pairs, so `search` finds a single character inside longer text (previously only a character standing on its own was found)
- `start_watcher` and `start_poll_watcher` wait for a just-changed file to stop changing before reading it (previously a file caught mid-save could be reported empty or cut short)
- `retrieve` exclusion compares edge keys exactly, so excluding a key that keeps a document extension removes only its edges (previously the edge key's extension was stripped before comparing)

## [0.34.0](https://github.com/iwe-org/iwe/compare/diwe-v0.33.0...diwe-v0.34.0) - 2026-11-19

### Added
- `RetrieveOptions::frontmatter` and `DocumentOutput::frontmatter`, the document's frontmatter in retrieve output, counted against `max_tokens`

### Changed
- `RetrieveOptions::exclude` also removes the excluded keys from every edge list in `DocumentOutput`

### Fixed
- `apply_changes` puts back every file it already removed, created or rewrote when a later write fails, and removes the directories it created for them (previously a failure part way through left the earlier changes on disk)

## [0.33.0](https://github.com/iwe-org/iwe/compare/diwe-v0.32.0...diwe-v0.33.0) - 2026-11-11

Workspace version bump — no user-visible changes in this crate.

## [0.32.0](https://github.com/iwe-org/iwe/compare/diwe-v0.31.0...diwe-v0.32.0) - 2026-11-07

Workspace version bump — no user-visible changes in this crate.

## [0.31.0](https://github.com/iwe-org/iwe/compare/diwe-v0.30.0...diwe-v0.31.0) - 2026-11-05

Workspace version bump — no user-visible changes in this crate.

## [0.30.0](https://github.com/iwe-org/iwe/compare/diwe-v0.29.3...diwe-v0.30.0) - 2026-11-02

Workspace version bump — no user-visible changes in this crate.

## [0.29.3](https://github.com/iwe-org/iwe/compare/diwe-v0.29.2...diwe-v0.29.3) - 2026-10-28

Workspace version bump — no user-visible changes in this crate.

## [0.29.2](https://github.com/iwe-org/iwe/compare/diwe-v0.29.1...diwe-v0.29.2) - 2026-10-28

Workspace version bump — no user-visible changes in this crate.

## [0.29.1](https://github.com/iwe-org/iwe/compare/diwe-v0.29.0...diwe-v0.29.1) - 2026-10-24

Workspace version bump — no user-visible changes in this crate.

## [0.29.0](https://github.com/iwe-org/iwe/compare/diwe-v0.28.0...diwe-v0.29.0) - 2026-10-20

Workspace version bump — no user-visible changes in this crate.

## [0.28.0](https://github.com/iwe-org/iwe/compare/diwe-v0.27.0...diwe-v0.28.0) - 2026-10-17

### Changed

- `DocumentFinder` sorts text fields with the graph's `TitleCollator` (codepoint order unless the graph was given a localized collator)

## [0.27.0](https://github.com/iwe-org/iwe/compare/diwe-v0.26.1...diwe-v0.27.0) - 2026-10-16

### Added

- An `engine` feature, on by default, that gates the search, tokens, find, retrieve, stats, schema and watcher modules and their crates (`bm25`, `tiktoken-rs`, `fuzzy-matcher`, `notify`, `csv`, `globset`); a dependent that only needs the configuration types builds with `default-features = false`

## [0.26.1](https://github.com/iwe-org/iwe/compare/diwe-v0.26.0...diwe-v0.26.1) - 2026-10-08

Workspace version bump — no user-visible changes in this crate.

## [0.26.0](https://github.com/iwe-org/iwe/compare/diwe-v0.25.0...diwe-v0.26.0) - 2026-10-07

Workspace version bump — no user-visible changes in this crate.

## [0.25.0](https://github.com/iwe-org/iwe/compare/diwe-v0.24.2...diwe-v0.25.0) - 2026-10-02

### Added

- `migrate_v3_to_v4` renames a configuration's `[library]` table to `[workspace]`.
- `require_documents` checks that every key names a document in the graph and reports all missing keys in one message.

### Changed

- `Configuration::workspace` is a `WorkspaceOptions` (was `library: LibraryOptions`); the field still accepts `library` when reading a config file.
- `workspace_path_in` replaces `library_path_in`.
- `Configuration::template()` writes `version = 4`.

### Deprecated

- `LibraryOptions` and `library_path_in` retained as deprecated aliases.

## [0.24.2](https://github.com/iwe-org/iwe/compare/diwe-v0.24.1...diwe-v0.24.2) - 2026-09-20

Workspace version bump — no user-visible changes in this crate.

## [0.24.1](https://github.com/iwe-org/iwe/compare/diwe-v0.24.0...diwe-v0.24.1) - 2026-09-16

### Added

- `write_file_if_changed` writes a file only when its content differs from what is on disk, and returns whether it wrote. `write_file` and `apply_changes` now go through it, so no document is replaced with the bytes it already holds.
- `key_escapes_workspace` tells whether a document key would leave the workspace root through a `..` segment or an absolute path, and `workspace_document_path` joins a key onto the workspace root only when it stays inside.

### Fixed

- `write_file` and `apply_changes` refuse a key that escapes the workspace root with an `InvalidInput` error, instead of creating, overwriting or deleting a file outside it.

## [0.24.0](https://github.com/iwe-org/iwe/compare/diwe-v0.23.2...diwe-v0.24.0) - 2026-09-08

Workspace version bump — no user-visible changes in this crate.

## [0.23.2](https://github.com/iwe-org/iwe/compare/diwe-v0.23.1...diwe-v0.23.2) - 2026-09-08

Workspace version bump — no user-visible changes in this crate.

## [0.23.1](https://github.com/iwe-org/iwe/compare/diwe-v0.23.0...diwe-v0.23.1) - 2026-09-06

Workspace version bump — no user-visible changes in this crate.

## [0.23.0](https://github.com/iwe-org/iwe/compare/diwe-v0.22.0...diwe-v0.23.0) - 2026-08-30

Workspace version bump — no user-visible changes in this crate.

## [0.22.0](https://github.com/iwe-org/iwe/compare/diwe-v0.21.0...diwe-v0.22.0) - 2026-08-29

Workspace version bump — no user-visible changes in this crate.

## [0.21.0](https://github.com/iwe-org/iwe/compare/diwe-v0.20.1...diwe-v0.21.0) - 2026-08-29

Workspace version bump — no user-visible changes in this crate.

## [0.20.1](https://github.com/iwe-org/iwe/compare/diwe-v0.20.0...diwe-v0.20.1) - 2026-08-24

Workspace version bump — no user-visible changes in this crate.

## [0.20.0](https://github.com/iwe-org/iwe/compare/diwe-v0.19.1...diwe-v0.20.0) - 2026-08-23

### Added
- `library_path_in` — resolves the library directory from a project root and a `Configuration`

### Changed
- The `validate_documents` family returns `ValidationRun` — the reports plus counts of validated documents and distinct schemas (was `Vec<KeyReport>`)
- `Configuration` and its nested option types reject unknown fields when deserialized (previously unknown keys were silently ignored)

## [0.19.1](https://github.com/iwe-org/iwe/compare/diwe-v0.19.0...diwe-v0.19.1) - 2026-08-14

Workspace version bump — no user-visible changes in this crate.

## [0.19.0](https://github.com/iwe-org/iwe/compare/diwe-v0.18.1...diwe-v0.19.0) - 2026-08-07

### Added
- Negated glob patterns in `SchemaBinding::match` — a `!`-prefixed pattern unbinds keys an earlier pattern matched. `SchemaBindings::schemas_for` applies patterns in order and the last matching one decides, gitignore-style, so a later pattern can re-include what a `!` removed; `\!` escapes a literal leading `!`.

## [0.18.1](https://github.com/iwe-org/iwe/compare/diwe-v0.18.0...diwe-v0.18.1) - 2026-08-02

Workspace version bump — no user-visible changes in this crate.

## [0.18.0](https://github.com/iwe-org/iwe/compare/diwe-v0.17.0...diwe-v0.18.0) - 2026-08-01

### Added
- `PathFilter` in the `fs` module — decides whether a path belongs to the library using the same hidden-file and ignore-file rules as `walk_md_paths`, so watching and the initial scan agree on which files count.
- `Bm25Index::avgdl_drift` — how far the corpus average document length has moved from the value the index was fit to.

### Changed
- `start_watcher` and `start_poll_watcher` skip hidden files and files excluded by `.gitignore` or `.ignore` (previously every file with a matching extension was reported).

### Fixed
- `Bm25Index` reuses document slots instead of abandoning one on every `upsert` and `remove`, so a long-lived index no longer grows with the number of edits made to it.
- `Bm25Index` re-fits its length normalization once the average document length drifts far enough from the fitted value, so incremental updates no longer score against stale corpus statistics.

## [0.17.0](https://github.com/iwe-org/iwe/compare/diwe-v0.16.0...diwe-v0.17.0) - 2026-07-28

Workspace version bump — no user-visible changes in this crate.

## [0.16.0](https://github.com/iwe-org/iwe/compare/diwe-v0.15.0...diwe-v0.16.0) - 2026-07-26

### Added
- `watcher` module — `start_watcher` and `start_poll_watcher` watch a project directory and report each change as an `FsChange` (`Update`/`Remove`) to a caller-supplied handler, mapping paths to document keys and reading file contents. Shared by the LSP server and the MCP server.

## [0.15.0](https://github.com/iwe-org/iwe/compare/diwe-v0.14.0...diwe-v0.15.0) - 2026-07-22

### Added
- `stats::SimilarityIndex::with_threshold` — sets the match level used by `similar` and `pairs`, so one built index can answer queries at several levels.
- `stats::DEFAULT_SIMILARITY_THRESHOLD` — the `0.85` match level used when no threshold is set.

## [0.14.0](https://github.com/iwe-org/iwe/compare/diwe-v0.13.0...diwe-v0.14.0) - 2026-07-21

Workspace version bump — no user-visible changes in this crate.

## [0.13.0](https://github.com/iwe-org/iwe/compare/diwe-v0.12.0...diwe-v0.13.0) - 2026-07-15

Workspace version bump — no user-visible changes in this crate.

## [0.12.0](https://github.com/iwe-org/iwe/compare/diwe-v0.11.0...diwe-v0.12.0) - 2026-07-12

### Added
- `config::RefsText` re-export and the `refs_text` field it sits on (`MarkdownOptions`/`DjotOptions`) — selects whether a markdown link's text is preserved (default) or normalized to the linked document's title.
- `stats` findings functions — `graph_findings` (whole-store orphan and dangling-link `Finding`s, discriminated by `Rule`) and `mutation_findings` (the same plus a similar-page check for the created/updated keys), with `orphan_keys` and the now-public `broken_links` behind them.
- `stats::SimilarityIndex` — a search index plus per-key token counts, built once per run (`SimilarityIndex::build`) and reused for `similar(key)` (near-identical pages for one key, as `stats::SimilarPage { key, score }`) and `pairs()` (every mutually-similar pair across the store, each once, computed concurrently). Duplicate detection uses mutual BM25 similarity with a token-size gate and a high threshold.
- `GraphStatistics.orphans` — the list of orphan keys behind the existing `orphaned_documents` count; `stats::KeyStatisticsReport` pairs a `KeyStatistics` with its similar pages. `index` pages (root `index` or any `<dir>/index`) are treated as intentional entry points and excluded from both the orphan list and the count.
- `search::Bm25Index` point-score API — `similar_to(key, floor)` (documents whose self-normalized score against `key`'s own embedding clears a floor, self excluded), `self_score(key)`, and `score_between(query_key, doc_key)`; `search_query::corpus_text` is now public.
- `[schemas]` config binding — `config::SchemaBinding` and `config::Patterns` types and the `Configuration.schemas` map bind document schemas to document keys by glob (a single glob or a list). The new `schema` module resolves and runs them: `schema::SchemaBindings` matches a key to its schema names, and `schema::validate_documents` compiles the bound schema files, validates a set of documents, and returns a `schema::KeyReport` per `(key, schema)` with violations.
- `schema::validate_pending_documents` (and `schema::validate_pending_documents_in`, which takes an explicit schemas directory) validate a set of pending `(Key, content)` documents against their bound schemas by building a throwaway graph, so a change can be checked before it is written. `schema::pending_from_changes` collects the touched documents from a `Changes` set, `schema::render_reports_text` renders a `KeyReport` list as text, and `config::schemas_dir_in` resolves the schemas directory under a given base path.
- `schema::validate_documents_against_file` — validate documents against one schema file directly, ignoring the `[schemas]` config bindings; reports are keyed by the file's stem.

### Changed
- `search` now orders tied scores deterministically (score descending, then key ascending); previously ties came back in arbitrary order.

## [0.11.0] - 2026-07-10

### Added
- `diwe` is the IWE engine library carved out of `liwe`. It carries the app-facing layer: `find` (BM25 / fuzzy search), `retrieve` (document expansion with token budgeting), `stats`, `tokens`, `fs` (filesystem / workspace loading), `graph_from_path`, and the `.iwe/config.toml` mapping (`config::Configuration`, `config::load_config`). It depends on `liwe` for the document kernel and re-exports `liwe`'s format/option types from `diwe::config`.
- `search` (the BM25 index) and `search_query` (BM25 + fuzzy resolvers, RRF fusion, `build_index`, `ranked` / `matched`, and an `execute` wrapper that resolves a query's `search` clause into scores and injects them into the `liwe` engine). `DocumentFinder::with_index` takes a caller-built index.
- `fs::apply_changes` — write a `Changes` set to a workspace (creates, updates, and removals), pruning any parent directories left empty by a removal.
