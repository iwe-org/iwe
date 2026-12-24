use crate::queries::{
    and, any_document, eq, filter, find, included_by, includes, inclusion_count, key_eq, key_in,
    key_ne, key_nin, key_starts_with, nor, or, reference_count, referenced_by, references,
};
use indoc::indoc;
use liwe::graph::Graph;
use liwe::model::config::MarkdownOptions;
use liwe::query::{
    CountCmp, CountPred, FindOp, InclusionAnchor, Outcome, ReferenceAnchor, execute,
};
use liwe::state::from_indoc;

fn run_find_keys(docs: &str, op: FindOp) -> Vec<String> {
    let graph = Graph::import(&from_indoc(docs), MarkdownOptions::default(), None);
    match execute(&find(op), &graph).expect("query succeeds") {
        Outcome::Find { matches, .. } => matches.into_iter().map(|m| m.key.to_string()).collect(),
        other => panic!("expected Find, got {:?}", other),
    }
}

fn assert_keys(docs: &str, op: FindOp, expected: &[&str]) {
    let mut actual = run_find_keys(docs, op);
    actual.sort();
    let mut expected: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    expected.sort();
    assert_eq!(actual, expected);
}

#[test]
fn key_eq_selects_one() {
    assert_keys(
        indoc! {"
            # A
            _
            # B
            _
            # C
        "},
        filter(key_eq("2")),
        &["2"],
    );
}

#[test]
fn key_in_selects_subset() {
    assert_keys(
        indoc! {"
            # A
            _
            # B
            _
            # C
        "},
        filter(key_in(&["1", "3"])),
        &["1", "3"],
    );
}

#[test]
fn key_ne_excludes() {
    assert_keys(
        indoc! {"
            # A
            _
            # B
            _
            # C
        "},
        filter(key_ne("2")),
        &["1", "3"],
    );
}

fn assert_named_keys(docs: &[(&str, &str)], op: FindOp, expected: &[&str]) {
    let state: liwe::model::State = docs
        .iter()
        .map(|(key, text)| (key.to_string(), text.to_string()))
        .collect();
    let graph = Graph::import(&state, MarkdownOptions::default(), None);
    let mut actual: Vec<String> = match execute(&find(op), &graph).expect("query succeeds") {
        Outcome::Find { matches, .. } => matches.into_iter().map(|m| m.key.to_string()).collect(),
        other => panic!("expected Find, got {:?}", other),
    };
    actual.sort();
    let mut expected: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    expected.sort();
    assert_eq!(actual, expected);
}

const NESTED_DOCS: &[(&str, &str)] = &[
    (
        "notes", "# Notes
",
    ),
    (
        "notes/alpha",
        "# Alpha
",
    ),
    (
        "notes/deep/beta",
        "# Beta
",
    ),
    (
        "notes-archive/gamma",
        "# Gamma
",
    ),
    (
        "other/delta",
        "# Delta
",
    ),
];

#[test]
fn key_starts_with_selects_subtree_and_hub() {
    assert_named_keys(
        NESTED_DOCS,
        filter(key_starts_with("notes")),
        &[
            "notes",
            "notes/alpha",
            "notes/deep/beta",
            "notes-archive/gamma",
        ],
    );
}

#[test]
fn key_starts_with_separator_excludes_hub_and_siblings() {
    assert_named_keys(
        NESTED_DOCS,
        filter(key_starts_with("notes/")),
        &["notes/alpha", "notes/deep/beta"],
    );
}

#[test]
fn key_starts_with_is_case_sensitive() {
    assert_named_keys(NESTED_DOCS, filter(key_starts_with("Notes/")), &[]);
}

#[test]
fn key_starts_with_negates_under_nor() {
    assert_named_keys(
        NESTED_DOCS,
        filter(nor(vec![key_starts_with("notes/")])),
        &["notes", "notes-archive/gamma", "other/delta"],
    );
}

#[test]
fn included_by_direct() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            # C
        "},
        filter(included_by(InclusionAnchor::with_max("1", 1))),
        &["2"],
    );
}

#[test]
fn included_by_skips_missing_documents() {
    assert_keys(
        indoc! {"
            [b](2)

            [missing](missing)
            _
            # B
        "},
        filter(included_by(InclusionAnchor::with_max("1", 1))),
        &["2"],
    );
}

#[test]
fn included_by_transitive() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            # C
        "},
        filter(included_by(InclusionAnchor::with_max("1", 5))),
        &["2", "3"],
    );
}

#[test]
fn included_by_range_excludes_direct() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            # C
        "},
        filter(included_by(InclusionAnchor::new("1", 2, 5))),
        &["3"],
    );
}

#[test]
fn includes_outbound() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            # C
        "},
        filter(includes(InclusionAnchor::with_max("3", 5))),
        &["1", "2"],
    );
}

#[test]
fn anchor_excluded_from_walk_results() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            # C
        "},
        filter(included_by(InclusionAnchor::with_max("1", 5))),
        &["2", "3"],
    );
}

#[test]
fn multi_anchor_intersects() {
    assert_keys(
        indoc! {"
            [c](3)
            _
            [c](3)
            _
            # C
        "},
        filter(and(vec![
            included_by(InclusionAnchor::with_max("1", 5)),
            included_by(InclusionAnchor::with_max("2", 5)),
        ])),
        &["3"],
    );
}

#[test]
fn references_by_inline_link_in_text() {
    assert_keys(
        indoc! {"
            # A

            See [other](2) for details.
            _
            # B
        "},
        filter(references(ReferenceAnchor::with_max("2", 1))),
        &["1"],
    );
}

#[test]
fn referenced_by_inline() {
    assert_keys(
        indoc! {"
            # A

            See [other](2) for details.
            _
            # B
        "},
        filter(referenced_by(ReferenceAnchor::with_max("1", 1))),
        &["2"],
    );
}

#[test]
fn missing_anchor_returns_empty() {
    assert_keys(
        indoc! {"
            # A
        "},
        filter(included_by(InclusionAnchor::with_max("does-not-exist", 5))),
        &[],
    );
}

#[test]
fn empty_corpus_returns_empty() {
    let graph = Graph::import(
        &std::collections::HashMap::new(),
        MarkdownOptions::default(),
        None,
    );
    let op = filter(key_eq("anything"));
    match execute(&find(op), &graph).expect("query succeeds") {
        Outcome::Find { matches, .. } => assert!(matches.is_empty()),
        other => panic!("{:?}", other),
    }
}

#[test]
fn graph_op_combines_with_frontmatter_predicate() {
    assert_keys(
        indoc! {"
            ---
            status: draft
            ---
            [b](2)
            _
            ---
            status: published
            ---
            # B
        "},
        filter(and(vec![
            included_by(InclusionAnchor::with_max("1", 5)),
            eq("status", "published"),
        ])),
        &["2"],
    );
}

#[test]
fn key_nin_excludes_listed() {
    assert_keys(
        indoc! {"
            # A
            _
            # B
            _
            # C
            _
            # D
        "},
        filter(key_nin(&["2", "4"])),
        &["1", "3"],
    );
}

#[test]
fn key_eq_against_missing_returns_empty() {
    assert_keys(
        indoc! {"
            # A
            _
            # B
        "},
        filter(key_eq("missing")),
        &[],
    );
}

#[test]
fn included_by_chain_at_depth_3() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            [d](4)
            _
            # D
        "},
        filter(included_by(InclusionAnchor::new("1", 3, 3))),
        &["4"],
    );
}

#[test]
fn includes_outbound_chain() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            [d](4)
            _
            # D
        "},
        filter(includes(InclusionAnchor::with_max("4", 5))),
        &["1", "2", "3"],
    );
}

#[test]
fn included_by_polyhierarchy_set_semantics() {
    assert_keys(
        indoc! {"
            [c](3)
            _
            [c](3)
            _
            # C
        "},
        filter(and(vec![
            included_by(InclusionAnchor::with_max("1", 5)),
            included_by(InclusionAnchor::with_max("2", 5)),
        ])),
        &["3"],
    );
}

#[test]
fn references_multi_hop() {
    assert_keys(
        indoc! {"
            See [b](2).
            _
            See [c](3).
            _
            # C
        "},
        filter(references(ReferenceAnchor::with_max("3", 2))),
        &["1", "2"],
    );
}

#[test]
fn referenced_by_skips_non_document_links() {
    assert_keys(
        indoc! {"
            # A

            See [b](2), [file](../dir/file.yaml) and [image](image.png).
            _
            # B
        "},
        filter(referenced_by(ReferenceAnchor::with_max("1", 1))),
        &["2"],
    );
}

#[test]
fn referenced_by_skips_missing_documents() {
    assert_keys(
        indoc! {"
            # A

            See [b](2) and [missing](missing).
            _
            # B
        "},
        filter(referenced_by(ReferenceAnchor::with_max("1", 1))),
        &["2"],
    );
}

#[test]
fn referenced_by_unknown_anchor_matches_nothing() {
    assert_keys(
        indoc! {"
            # A

            See [b](2).
            _
            # B
        "},
        filter(referenced_by(ReferenceAnchor::with_max("missing", 1))),
        &[],
    );
}

#[test]
fn referenced_by_multi_hop() {
    assert_keys(
        indoc! {"
            See [b](2).
            _
            See [c](3).
            _
            # C
        "},
        filter(referenced_by(ReferenceAnchor::with_max("1", 2))),
        &["2", "3"],
    );
}

#[test]
fn reference_self_link_excluded_from_walk() {
    assert_keys(
        indoc! {"
            See [self](1).
        "},
        filter(references(ReferenceAnchor::with_max("1", 1))),
        &[],
    );
}

#[test]
fn referenced_by_range_excludes_direct() {
    assert_keys(
        indoc! {"
            See [b](2).
            _
            See [c](3).
            _
            # C
        "},
        filter(referenced_by(ReferenceAnchor::new("1", 2, 3))),
        &["3"],
    );
}

#[test]
fn or_of_two_graph_ops() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            # C
        "},
        filter(or(vec![
            key_eq("1"),
            included_by(InclusionAnchor::with_max("2", 1)),
        ])),
        &["1", "3"],
    );
}

#[test]
fn nor_wraps_walk() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            # B
            _
            # C
        "},
        filter(nor(vec![included_by(InclusionAnchor::with_max("1", 5))])),
        &["1", "3"],
    );
}

#[test]
fn nor_excludes_union_of_children() {
    assert_keys(
        indoc! {"
            # A
            _
            # B
            _
            # C
        "},
        filter(nor(vec![key_eq("1"), key_eq("3")])),
        &["2"],
    );
}

#[test]
fn combined_three_predicates_hub_under_anchor() {
    assert_keys(
        indoc! {"
            ---
            status: draft
            ---
            [hub](2)
            _
            ---
            status: draft
            ---
            [a](3)

            [b](4)

            [c](5)
            _
            # A
            _
            # B
            _
            # C
        "},
        filter(and(vec![
            eq("status", "draft"),
            included_by(InclusionAnchor::with_max("1", 5)),
        ])),
        &["2"],
    );
}

#[test]
fn or_anchor_or_descendants() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [c](3)
            _
            # C
        "},
        filter(or(vec![
            key_eq("1"),
            included_by(InclusionAnchor::with_max("1", 5)),
        ])),
        &["1", "2", "3"],
    );
}

#[test]
fn exclude_inside_descendants() {
    assert_keys(
        indoc! {"
            [b](2)

            [c](3)
            _
            # B
            _
            # C
        "},
        filter(and(vec![
            included_by(InclusionAnchor::with_max("1", 5)),
            key_ne("3"),
        ])),
        &["2"],
    );
}

#[test]
fn disconnected_components() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            # B
            _
            [d](4)
            _
            # D
        "},
        filter(included_by(InclusionAnchor::with_max("1", 100))),
        &["2"],
    );
}

#[test]
fn sort_after_graph_filter() {
    use crate::queries::exists;
    use liwe::query::Sort;
    assert_keys(
        indoc! {"
            ---
            created: 2026-03-01
            ---
            [b](2)
            _
            ---
            created: 2026-01-01
            ---
            [d](4)
            _
            # B
            _
            # D
        "},
        FindOp::new()
            .filter(exists("created", true))
            .sort(Sort::asc("created"))
            .limit(2),
        &["1", "2"],
    );
}

#[test]
fn included_by_match_anchors_by_frontmatter() {
    assert_keys(
        indoc! {"
            ---
            kind: project
            ---
            [c](3)
            _
            ---
            kind: project
            ---
            [d](4)
            _
            # C
            _
            # D
        "},
        filter(included_by(InclusionAnchor::with_match(
            eq("kind", "project"),
            1,
            5,
        ))),
        &["3", "4"],
    );
}

#[test]
fn included_by_match_anchors_by_key_in() {
    assert_keys(
        indoc! {"
            [c](3)
            _
            [d](4)
            _
            [e](5)
            _
            # D
            _
            # E
        "},
        filter(included_by(InclusionAnchor::with_match(
            key_in(&["1", "2"]),
            1,
            5,
        ))),
        &["3", "4", "5"],
    );
}

#[test]
fn included_by_match_keeps_anchors_included_by_other_anchors() {
    assert_keys(
        indoc! {"
            ---
            kind: project
            ---
            [b](2)
            _
            ---
            kind: project
            ---
            [c](3)
            _
            # C
        "},
        filter(included_by(InclusionAnchor::with_match(
            eq("kind", "project"),
            1,
            5,
        ))),
        &["2", "3"],
    );
}

const INCLUSION_CHAIN: &str = "[b](2)\n_\n[c](3)\n_\n# C\n";
const INCLUSION_CHAIN_4: &str = "[b](2)\n_\n[c](3)\n_\n[d](4)\n_\n# D\n";

#[test]
fn included_by_size_zero_selects_roots() {
    assert_keys(
        INCLUSION_CHAIN,
        filter(included_by(inclusion_count(
            any_document(),
            1,
            CountPred::eq(0),
        ))),
        &["1"],
    );
}

#[test]
fn included_by_size_zero_unbounded_matches_direct() {
    assert_keys(
        INCLUSION_CHAIN,
        filter(included_by(inclusion_count(
            any_document(),
            u32::MAX,
            CountPred::eq(0),
        ))),
        &["1"],
    );
}

#[test]
fn includes_size_zero_selects_leaves() {
    assert_keys(
        INCLUSION_CHAIN,
        filter(includes(inclusion_count(
            any_document(),
            1,
            CountPred::eq(0),
        ))),
        &["3"],
    );
}

#[test]
fn included_by_size_bounded_transitive_count() {
    assert_keys(
        INCLUSION_CHAIN_4,
        filter(included_by(inclusion_count(
            any_document(),
            u32::MAX,
            CountPred::new(vec![CountCmp::Gte(2)]),
        ))),
        &["3", "4"],
    );
}

#[test]
fn included_by_size_filtered_by_match() {
    assert_keys(
        indoc! {"
            ---
            status: active
            ---
            [c](3)
            _
            ---
            status: draft
            ---
            [c](3)
            _
            # C
        "},
        filter(included_by(inclusion_count(
            eq("status", "active"),
            1,
            CountPred::new(vec![CountCmp::Gte(1)]),
        ))),
        &["3"],
    );
}

#[test]
fn included_by_size_filtered_exact_count_excludes() {
    assert_keys(
        indoc! {"
            ---
            status: active
            ---
            [c](3)
            _
            ---
            status: draft
            ---
            [c](3)
            _
            # C
        "},
        filter(included_by(inclusion_count(
            eq("status", "active"),
            1,
            CountPred::eq(2),
        ))),
        &[],
    );
}

#[test]
fn referenced_by_size_zero_selects_orphans() {
    assert_keys(
        indoc! {"
            See [x](3).
            _
            See [x](3).
            _
            # C
        "},
        filter(referenced_by(reference_count(
            any_document(),
            1,
            CountPred::eq(0),
        ))),
        &["1", "2"],
    );
}

#[test]
fn referenced_by_size_gte_selects_hubs() {
    assert_keys(
        indoc! {"
            See [x](3).
            _
            See [x](3).
            _
            # C
        "},
        filter(referenced_by(reference_count(
            any_document(),
            1,
            CountPred::new(vec![CountCmp::Gte(2)]),
        ))),
        &["3"],
    );
}

#[test]
fn references_size_excludes_self_in_cycle() {
    assert_keys(
        indoc! {"
            See [b](2).
            _
            See [a](1).
        "},
        filter(references(reference_count(
            any_document(),
            u32::MAX,
            CountPred::eq(1),
        ))),
        &["1", "2"],
    );
}

#[test]
fn includes_size_conjunction_with_frontmatter() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            ---
            status: draft
            ---
            # B
        "},
        filter(and(vec![
            includes(inclusion_count(any_document(), 1, CountPred::eq(0))),
            eq("status", "draft"),
        ])),
        &["2"],
    );
}

const EXTENSION_KEY_DOCS: &[(&str, &str)] = &[
    ("page", "# Page\n"),
    ("page.md", "# Other\n\n[Child](child)\n"),
    ("child", "# Child\n"),
];

#[test]
fn key_eq_prefers_a_key_that_keeps_its_extension() {
    assert_named_keys(EXTENSION_KEY_DOCS, filter(key_eq("page.md")), &["page.md"]);
}

#[test]
fn key_eq_strips_the_extension_when_no_such_key_exists() {
    assert_named_keys(
        &[("page", "# Page\n"), ("other", "# Other\n")],
        filter(key_eq("page.md")),
        &["page"],
    );
}

#[test]
fn key_nin_excludes_only_the_key_that_keeps_its_extension() {
    assert_named_keys(
        EXTENSION_KEY_DOCS,
        filter(key_nin(&["page.md"])),
        &["child", "page"],
    );
}

#[test]
fn included_by_resolves_an_anchor_key_that_keeps_its_extension() {
    assert_named_keys(
        EXTENSION_KEY_DOCS,
        filter(included_by(InclusionAnchor::with_max("page.md", 1))),
        &["child"],
    );
}

const CHAIN_AND_LOOSE: &str = "[b](2)\n_\n[c](3)\n_\n# C\n_\n# D\n";
const REFERENCE_CHAIN: &str = "# A\n\nSee [b](2).\n_\n# B\n\nSee [c](3).\n_\n# C\n";

#[test]
fn included_by_any_document_selects_included_documents() {
    assert_keys(
        CHAIN_AND_LOOSE,
        filter(included_by(InclusionAnchor::with_match(
            any_document(),
            1,
            1,
        ))),
        &["2", "3"],
    );
}

#[test]
fn nor_included_by_any_document_selects_roots() {
    assert_keys(
        CHAIN_AND_LOOSE,
        filter(nor(vec![included_by(InclusionAnchor::with_match(
            any_document(),
            1,
            1,
        ))])),
        &["1", "4"],
    );
}

#[test]
fn included_by_without_size_agrees_with_size_at_least_one() {
    let anchors = || key_in(&["1", "2"]);
    assert_keys(
        CHAIN_AND_LOOSE,
        filter(included_by(InclusionAnchor::with_match(anchors(), 1, 2))),
        &["2", "3"],
    );
    assert_keys(
        CHAIN_AND_LOOSE,
        filter(included_by(inclusion_count(
            anchors(),
            2,
            CountPred::at_least_one(),
        ))),
        &["2", "3"],
    );
}

#[test]
fn includes_keeps_anchors_that_include_other_anchors() {
    assert_keys(
        CHAIN_AND_LOOSE,
        filter(includes(InclusionAnchor::with_match(
            key_in(&["2", "3"]),
            1,
            5,
        ))),
        &["1", "2"],
    );
}

#[test]
fn included_by_with_min_depth_zero_never_matches_the_anchor_itself() {
    assert_keys(
        CHAIN_AND_LOOSE,
        filter(included_by(InclusionAnchor::with_match(key_eq("1"), 0, 5))),
        &["2", "3"],
    );
}

#[test]
fn included_by_in_a_cycle_never_matches_the_anchor_itself() {
    assert_keys(
        indoc! {"
            [b](2)
            _
            [a](1)
        "},
        filter(included_by(InclusionAnchor::with_match(key_eq("1"), 1, 5))),
        &["2"],
    );
}

#[test]
fn referenced_by_any_document_selects_linked_documents() {
    assert_keys(
        REFERENCE_CHAIN,
        filter(referenced_by(ReferenceAnchor::with_match(
            any_document(),
            1,
            1,
        ))),
        &["2", "3"],
    );
}

#[test]
fn references_keeps_anchors_that_reference_other_anchors() {
    assert_keys(
        REFERENCE_CHAIN,
        filter(references(ReferenceAnchor::with_match(
            key_in(&["2", "3"]),
            1,
            1,
        ))),
        &["1", "2"],
    );
}
