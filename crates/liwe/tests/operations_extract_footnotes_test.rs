use std::time::SystemTime;

use indoc::indoc;
use pretty_assertions::assert_str_eq;

use liwe::graph::{Graph, GraphContext};
use liwe::model::Key;
use liwe::operations::{extract, sections, ExtractConfig};

fn extract_section(source: &str, title: &str) -> (String, String) {
    let mut graph = Graph::new();
    graph.insert_document(Key::name("note"), source.to_string());

    let key = Key::name("note");
    let tree = (&graph).collect(&key);
    let section_id = sections(&tree)
        .into_iter()
        .find(|section| section.title == title)
        .expect("section to exist")
        .id;

    let changes = extract(
        &graph,
        &key,
        section_id,
        &ExtractConfig::default(),
        SystemTime::now(),
    )
    .expect("extract succeeds");

    (changes.creates[0].1.clone(), changes.updates[0].1.clone())
}

fn assert_extract(source: &str, title: &str, created: &str, updated: &str) {
    let (actual_created, actual_updated) = extract_section(source, title);
    assert_str_eq!(created, actual_created);
    assert_str_eq!(updated, actual_updated);
}

#[test]
fn definition_inside_section_goes_with_it() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.[^a]

            [^a]: first note

            ## Second

            Second text.
            "},
        "First",
        indoc! {"
            # First

            First text.[^a]

            [^a]: first note
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.
            "},
    );
}

#[test]
fn end_of_note_definition_referenced_only_by_section_is_moved() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.[^a]

            ## Second

            Second text.[^b]

            [^a]: first note

            [^b]: second note
            "},
        "First",
        indoc! {"
            # First

            First text.[^a]

            [^a]: first note
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.[^b]

            [^b]: second note
            "},
    );
}

#[test]
fn end_of_note_definition_referenced_by_both_is_copied() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.[^a]

            ## Second

            Second text.[^a]

            [^a]: shared note
            "},
        "First",
        indoc! {"
            # First

            First text.[^a]

            [^a]: shared note
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.[^a]

            [^a]: shared note
            "},
    );
}

#[test]
fn last_section_leaves_definitions_of_earlier_sections() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.[^a]

            ## Second

            Second text.[^b]

            [^a]: first note

            [^b]: second note
            "},
        "Second",
        indoc! {"
            # Second

            Second text.[^b]

            [^b]: second note
            "},
        indoc! {"
            # Note

            [Second](second)

            ## First

            First text.[^a]

            [^a]: first note
            "},
    );
}

#[test]
fn definition_inside_section_referenced_by_both_is_copied_to_source() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.[^a]

            [^a]: shared note

            ## Second

            Second text.[^a]
            "},
        "First",
        indoc! {"
            # First

            First text.[^a]

            [^a]: shared note
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.[^a]

            [^a]: shared note
            "},
    );
}

#[test]
fn definition_referenced_by_moved_definition_moves_with_it() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.[^a]

            ## Second

            Second text.

            [^a]: first note see[^d]

            [^d]: second note
            "},
        "First",
        indoc! {"
            # First

            First text.[^a]

            [^a]: first note see[^d]

            [^d]: second note
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.
            "},
    );
}

#[test]
fn definition_referenced_by_definition_moved_back_moves_back() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.

            [^a]: first note see[^d]

            [^d]: second note

            ## Second

            Second text.[^a]
            "},
        "First",
        indoc! {"
            # First

            First text.
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.[^a]

            [^a]: first note see[^d]

            [^d]: second note
            "},
    );
}

#[test]
fn definitions_referencing_each_other_move_together() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.[^a]

            ## Second

            Second text.

            [^a]: first note see[^b]

            [^b]: second note see[^a]
            "},
        "First",
        indoc! {"
            # First

            First text.[^a]

            [^a]: first note see[^b]

            [^b]: second note see[^a]
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.
            "},
    );
}

#[test]
fn unreferenced_definitions_stay_in_place() {
    assert_extract(
        indoc! {"
            # Note

            ## First

            First text.

            [^x]: first unused note

            ## Second

            Second text.

            [^y]: second unused note
            "},
        "First",
        indoc! {"
            # First

            First text.

            [^x]: first unused note
            "},
        indoc! {"
            # Note

            [First](first)

            ## Second

            Second text.

            [^y]: second unused note
            "},
    );
}
