use crate::queries::{filter, find, included_by, inclusion, reference, referenced_by};
use indoc::indoc;
use liwe::graph::{Graph, GraphContext};
use liwe::markdown::MarkdownReader;
use liwe::model::config::{DjotOptions, FormatOptions, FormattingOptions, MarkdownOptions};
use liwe::model::node::Node;
use liwe::model::tree::Tree;
use liwe::model::Key;
use liwe::query::block::BlockPredicate;
use liwe::query::block_eval::BlockIndex;
use liwe::query::{execute, Filter, Outcome};
use liwe::state::from_indoc;
use pretty_assertions::assert_str_eq;

fn normalize(markdown: &str) -> String {
    let mut graph = Graph::new();
    graph.from_markdown("key".into(), markdown, MarkdownReader::new());
    graph.to_markdown(&"key".into())
}

fn assert_normalized(markdown: &str, expected: &str) {
    let once = normalize(markdown);
    assert_str_eq!(expected, once);
    assert_str_eq!(once, normalize(&once));
}

fn assert_round_trip(markdown: &str) {
    assert_normalized(markdown, markdown);
}

fn preserving_newlines(markdown: &str) -> String {
    let mut graph = Graph::new_with_options(MarkdownOptions {
        formatting: FormattingOptions {
            preserve_newlines: Some(true),
            ..Default::default()
        },
        ..Default::default()
    });
    graph.from_markdown("key".into(), markdown, MarkdownReader::new());
    graph.to_markdown(&"key".into())
}

fn assert_preserving_newlines(markdown: &str, expected: &str) {
    let once = preserving_newlines(markdown);
    assert_str_eq!(expected, once);
    assert_str_eq!(once, preserving_newlines(&once));
}

fn wrapped(markdown: &str, width: usize) -> String {
    let mut graph = Graph::new_with_options(MarkdownOptions {
        formatting: FormattingOptions {
            wrap_column: Some(width),
            ..Default::default()
        },
        ..Default::default()
    });
    graph.from_markdown("key".into(), markdown, MarkdownReader::new());
    graph.to_markdown(&"key".into())
}

fn assert_wrapped(markdown: &str, width: usize, expected: &str) {
    let once = wrapped(markdown, width);
    assert_str_eq!(expected, once);
    assert_str_eq!(once, wrapped(&once, width));
}

#[test]
fn one_word_definition() {
    assert_round_trip(indoc! {"
        Some text.[^n]

        [^n]: word
        "});
}

#[test]
fn several_words_definition() {
    assert_round_trip(indoc! {"
        Some text.[^n]

        [^n]: first second third
        "});
}

#[test]
fn several_paragraphs_definition() {
    assert_round_trip(indoc! {"
        Some text.[^n]

        [^n]: First paragraph.

            Second paragraph.
        "});
}

#[test]
fn lazy_continuation_line_is_joined() {
    assert_normalized(
        indoc! {"
            Some text.[^n]

            [^n]: first line
            second line
            "},
        indoc! {"
            Some text.[^n]

            [^n]: first line second line
            "},
    );
}

#[test]
fn lazy_continuation_line_is_indented() {
    assert_preserving_newlines(
        indoc! {"
            Some text.[^n]

            [^n]: first line
            second line
            "},
        indoc! {"
            Some text.[^n]

            [^n]: first line
                second line
            "},
    );
}

#[test]
fn definition_with_list_and_code_block() {
    assert_round_trip(indoc! {"
        Some text.[^n]

        [^n]: Intro.

            - first
            - second

            ```
            code
            ```
        "});
}

#[test]
fn definition_stays_in_its_section() {
    assert_round_trip(indoc! {"
        # Title

        ## First

        Text.[^n]

        [^n]: note

        ## Second

        Other text.
        "});
}

#[test]
fn reference_in_heading() {
    let markdown = indoc! {"
        # Title[^n]

        [^n]: note
        "};
    assert_round_trip(markdown);

    let mut graph = Graph::new();
    graph.from_markdown("key".into(), markdown, MarkdownReader::new());
    assert_eq!(
        Some("Title".to_string()),
        graph.get_key_title(&Key::name("key"))
    );
}

#[test]
fn markdown_reference_without_definition_is_text() {
    assert_round_trip(indoc! {"
        Some text.[^missing]
        "});
}

#[test]
fn several_references_and_definition_before_reference() {
    assert_round_trip(indoc! {"
        [^n]: note

        First.[^n] Second.[^n]

        Third.[^n]
        "});
}

#[test]
fn labels_are_kept_as_written() {
    assert_round_trip(indoc! {"
        First.[^Word] Second.[^42] Third.[^word]

        [^Word]: first note

        [^42]: second note
        "});
}

#[test]
fn empty_definition() {
    assert_round_trip(indoc! {"
        Some text.[^n]

        [^n]:
        "});
}

#[test]
fn definition_inside_quote() {
    assert_round_trip(indoc! {"
        > Some text.[^n]
        >
        > [^n]: note
        "});
}

#[test]
fn definition_inside_list_item() {
    assert_round_trip(indoc! {"
        - Some text.[^n]

          [^n]: note
        "});
}

#[test]
fn wrapping_keeps_reference_with_word() {
    assert_wrapped(
        indoc! {"
            First second third fourth.[^n] Fifth sixth seventh [^n] eighth.

            [^n]: note
            "},
        24,
        indoc! {"
            First second third
            fourth.[^n] Fifth sixth
            seventh [^n] eighth.

            [^n]: note
            "},
    );
}

#[test]
fn wrapping_first_line_of_definition_fits_width() {
    assert_wrapped(
        indoc! {"
            Some text.[^long-label]

            [^long-label]: first second third fourth fifth sixth seventh eighth ninth tenth
            "},
        40,
        indoc! {"
            Some text.[^long-label]

            [^long-label]: first second third fourth
                fifth sixth seventh eighth ninth
                tenth
            "},
    );
}

#[test]
fn marker_inside_code_span_stays_code() {
    assert_round_trip(indoc! {"
        Some `[^n]` text.[^n]

        [^n]: note
        "});
}

#[test]
fn escaped_marker_with_definition_stays_text() {
    assert_round_trip(indoc! {"
        Some \\[^n] text.[^n]

        [^n]: note
        "});
}

#[test]
fn escaped_marker_in_table_cell_stays_text() {
    assert_round_trip(indoc! {"
        Some text.[^n]

        | first     | second |
        | --------- | ------ |
        | one \\[^n] | two    |

        [^n]: note
        "});
}

#[test]
fn reference_in_table_cell_stays_reference() {
    assert_round_trip(indoc! {"
        | first   | second |
        | ------- | ------ |
        | one[^n] | two    |

        [^n]: note
        "});
}

#[test]
fn escaped_marker_without_definition_stays_text() {
    assert_normalized(
        indoc! {"
            Some \\[^n] text.
            "},
        indoc! {"
            Some [^n] text.
            "},
    );
}

#[test]
fn escaped_definition_at_paragraph_start_stays_paragraph() {
    assert_round_trip(indoc! {"
        \\[^n]: text
        "});
}

#[test]
fn escaped_definition_on_following_line_stays_paragraph() {
    let markdown = indoc! {"
        First line
        \\[^n]: text
        "};
    assert_preserving_newlines(markdown, markdown);
}

#[test]
fn indented_blocks_after_definition_are_absorbed() {
    assert_normalized(
        indoc! {"
            Some text.[^n]

            [^n]: word

                code

                | first | second |
                |---|---|
                | one | two |

                # Heading
            "},
        indoc! {"
            Some text.[^n]

            [^n]: word

                code

                | first | second |
                | ----- | ------ |
                | one   | two    |

                # Heading
            "},
    );
}

#[test]
fn bracketed_text_with_defined_reference_is_not_a_link() {
    assert_round_trip(indoc! {"
        [text [^n]](target)

        [^n]: note
        "});
}

#[test]
fn bracketed_text_with_undefined_reference_is_a_link() {
    assert_normalized(
        indoc! {"
            [text [^n]](target)
            "},
        indoc! {"
            [text \\[^n\\]](target)
            "},
    );
}

#[test]
fn link_reference_definition_is_unchanged() {
    assert_normalized(
        indoc! {"
            Some [label] text.

            [label]: target
            "},
        indoc! {"
            Some [label](target) text.
            "},
    );
}

fn import(docs: &str) -> Graph {
    Graph::import(&from_indoc(docs), MarkdownOptions::default(), None)
}

fn import_djot(docs: &str) -> Graph {
    Graph::import(
        &from_indoc(docs),
        FormatOptions::Djot(DjotOptions::default()),
        None,
    )
}

fn found_keys(graph: &Graph, query: Filter) -> Vec<String> {
    match execute(&find(filter(query)), graph).expect("query succeeds") {
        Outcome::Find { matches, .. } => {
            let mut keys: Vec<String> = matches.into_iter().map(|m| m.key.to_string()).collect();
            keys.sort();
            keys
        }
        other => panic!("expected Find, got {:?}", other),
    }
}

fn block_kinds(graph: &Graph, key: &str) -> Vec<String> {
    let index = BlockIndex::build(graph, &Key::name(key));
    index
        .select(&BlockPredicate::empty())
        .into_iter()
        .map(|i| index.kind_name(i).to_string())
        .collect()
}

fn has_block_reference(tree: &Tree) -> bool {
    matches!(tree.node, Node::Reference(_)) || tree.children.iter().any(has_block_reference)
}

fn assert_footnote_link_is_inline(docs: &str, kinds: &[&str]) {
    assert_footnote_link_is_inline_in(import(docs), docs, kinds);
}

fn assert_footnote_link_is_inline_in(graph: Graph, docs: &str, kinds: &[&str]) {
    let tree = (&graph).collect(&Key::name("1"));

    assert!(!has_block_reference(&tree));
    assert_eq!(
        Vec::<String>::new(),
        found_keys(&graph, included_by(inclusion("1", 1)))
    );
    assert_eq!(
        vec!["2".to_string()],
        found_keys(&graph, referenced_by(reference("1", 1)))
    );
    assert_eq!(
        kinds
            .iter()
            .map(|kind| kind.to_string())
            .collect::<Vec<_>>(),
        block_kinds(&graph, "1")
    );
    assert_eq!(
        docs.split("\n_\n").next().unwrap().trim(),
        graph.to_markdown(&Key::name("1")).trim_end()
    );
}

#[test]
fn link_inside_definition_is_a_reference() {
    let graph = import(indoc! {"
        Text.[^n]

        [^n]: See [Target](2) for more.
        _
        # Target
        "});

    assert_eq!(
        vec!["2".to_string()],
        found_keys(&graph, referenced_by(reference("1", 1)))
    );
    assert_eq!(
        vec!["1".to_string()],
        graph
            .get_document_references_to(&Key::name("2"))
            .into_iter()
            .map(|reference| reference.source_key.to_string())
            .collect::<Vec<_>>()
    );
}

#[test]
fn definition_with_lone_link_is_not_an_inclusion() {
    assert_footnote_link_is_inline(
        indoc! {"
            Text.[^n]

            [^n]: [Target](2)
            _
            # Target
            "},
        &["paragraph", "footnote", "paragraph"],
    );
}

#[test]
fn definition_with_lone_link_item_is_not_an_inclusion() {
    assert_footnote_link_is_inline(
        indoc! {"
            Text.[^n]

            [^n]: Intro.

                - [Target](2)
            _
            # Target
            "},
        &["paragraph", "footnote", "paragraph", "list", "item"],
    );
}

#[test]
fn link_followed_by_reference_is_not_an_inclusion() {
    assert_footnote_link_is_inline(
        indoc! {"
            [Target](2)[^n]

            [^n]: note
            _
            # Target
            "},
        &["paragraph", "footnote", "paragraph"],
    );
}

#[test]
fn djot_definition_with_lone_link_is_not_an_inclusion() {
    let docs = indoc! {"
        Text.[^n]

        [^n]: [Target](2)
        _
        # Target
        "};
    assert_footnote_link_is_inline_in(
        import_djot(docs),
        docs,
        &["paragraph", "footnote", "paragraph"],
    );
}
