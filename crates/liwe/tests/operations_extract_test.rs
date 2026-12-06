use std::time::SystemTime;

use indoc::indoc;
use pretty_assertions::assert_str_eq;

use liwe::graph::{Graph, GraphContext};
use liwe::model::Key;
use liwe::operations::{extract, sections, ExtractConfig};

fn assert_extract(source: &str, title: &str, created: &str, updated: &str) {
    assert_extract_with_template(source, title, "part", "part", created, updated);
}

fn assert_extract_with_template(
    source: &str,
    title: &str,
    key_template: &str,
    created_key: &str,
    created: &str,
    updated: &str,
) {
    let mut graph = Graph::new();
    graph.insert_document(Key::name("note"), source.to_string());

    let key = Key::name("note");
    let tree = (&graph).collect(&key);
    let section_id = sections(&tree)
        .into_iter()
        .find(|section| section.title == title)
        .expect("section to exist")
        .id;

    let config = ExtractConfig {
        key_template: key_template.to_string(),
        ..ExtractConfig::default()
    };

    let changes =
        extract(&graph, &key, section_id, &config, SystemTime::now()).expect("extract succeeds");

    assert_str_eq!(created_key, changes.creates[0].0.to_string());
    assert_str_eq!(created, changes.creates[0].1);
    assert_str_eq!(updated, changes.updates[0].1);
}

#[test]
fn nested_heading() {
    assert_extract(
        indoc! {"
            # Top

            ## Part

            ### Detail

            text
            "},
        "Part",
        indoc! {"
            # Part

            ## Detail

            text
            "},
        indoc! {"
            # Top

            [Part](part)
            "},
    );
}

#[test]
fn second_of_two_top_level_headings() {
    assert_extract(
        indoc! {"
            # First

            text

            # Second

            ## Child

            other
            "},
        "Second",
        indoc! {"
            # Second

            ## Child

            other
            "},
        indoc! {"
            [Second](part)

            # First

            text
            "},
    );
}

#[test]
fn first_of_two_top_level_headings() {
    assert_extract(
        indoc! {"
            # First

            text

            # Second

            other
            "},
        "First",
        indoc! {"
            # First

            text
            "},
        indoc! {"
            [First](part)

            # Second

            other
            "},
    );
}

#[test]
fn top_level_heading_below_title_level() {
    assert_extract(
        indoc! {"
            ## Lone

            ### Child

            text

            ## Other
            "},
        "Lone",
        indoc! {"
            # Lone

            ## Child

            text
            "},
        indoc! {"
            [Lone](part)

            ## Other
            "},
    );
}

#[test]
fn single_title_keeps_front_matter() {
    assert_extract(
        indoc! {"
            ---
            tag: value
            ---

            # Title

            text

            ## Child
            "},
        "Title",
        indoc! {"
            # Title

            text

            ## Child
            "},
        indoc! {"
            ---
            tag: value
            ---

            [Title](part)
            "},
    );
}

#[test]
fn top_level_heading_uses_document_title_as_parent() {
    assert_extract_with_template(
        indoc! {"
            # First

            # Second
            "},
        "Second",
        "{{parent.slug}}/{{slug}}",
        "first/second",
        indoc! {"
            # Second
            "},
        indoc! {"
            [Second](first/second)

            # First
            "},
    );
}
