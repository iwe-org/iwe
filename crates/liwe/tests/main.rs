#![deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro)]

#[allow(dead_code)]
mod blocks;
mod comments_test;
mod djot_roundtrip;
mod footnotes_test;
mod formatting_test;
mod frontmatter_title_test;
mod html_test;
mod links_test;
mod live_resolution_test;
mod normalization_escapes;
mod normalization_headers;
mod normalization_html;
mod normalization_lists;
mod normalization_metadata;
mod normalization_misc;
mod normalization_raw;
mod operations_extract_footnotes_test;
mod operations_extract_test;
mod operations_inline_test;
mod operations_rename_test;
#[allow(dead_code)]
mod queries;
mod query_block_update;
mod query_blocks;
mod query_content_filter;
mod query_count;
mod query_delete;
mod query_deserialize;
mod query_filter_expression;
mod query_find;
mod query_frontmatter_prefixes;
mod query_graph;
mod query_scores;
mod query_update;
mod root_keys_test;
mod roundtrip_test;
mod squash_test;
mod task_items_test;
mod toc_test;
mod wide_document_test;
mod writer_escaping_test;
