use indoc::indoc;

use crate::fixture::*;

#[test]
fn single_reference() {
    Fixture::with(indoc! {"
        # doc1

        [target](3)
        _
        # doc2

        [target](3)
        _
        # target
        "})
    .references(
        uri(1).to_reference_params(2, 1, false),
        vec![uri(2).to_location(2, 3)],
    );
}

#[test]
fn two_references() {
    Fixture::with(indoc! {"
        # doc1

        [target](4)
        _
        # doc2

        [target](4)
        _
        # doc3

        [target](4)
        _
        # target
        "})
    .references(
        uri(1).to_reference_params(2, 1, false),
        vec![uri(2).to_location(2, 3), uri(3).to_location(2, 3)],
    );
}

#[test]
fn link() {
    Fixture::with(indoc! {"
        # header 1

        text and link [target](2)
        _
        # target
        "})
    .references(uri(1).to_reference_params(2, 15, false), vec![]);
}

#[test]
fn references_on_link_with_declaration_uses_link_target() {
    Fixture::with_documents(vec![
        ("1", "# doc1\n\ntext [b](2) more\n"),
        ("2", "# target b\n"),
        ("3", "# doc3\n\ntext [a](1) more\n"),
        ("4", "# doc4\n\ntext [b](2) more\n"),
    ])
    .references(
        uri_from("1").to_reference_params(2, 6, true),
        vec![uri_from("4").to_location(2, 3)],
    );
}

#[test]
fn wiki_link_reference_resolves_target_in_another_directory() {
    Fixture::with_documents(vec![
        ("first/note", "[[target]]\n"),
        ("third/note", "[[target]]\n"),
        ("second/target", "# target\n"),
    ])
    .references(
        uri_from("first/note").to_reference_params(0, 3, false),
        vec![uri_from("third/note").to_location(0, 1)],
    );
}

#[test]
fn footnote_references_from_reference() {
    Fixture::with(indoc! {"
        Text.[^n] More.[^n]

        [^n]: note
        "})
    .references(
        uri(1).to_reference_params(0, 6, true),
        vec![
            lsp_types::Location::new(uri(1), footnote_range(0, 5, 9)),
            lsp_types::Location::new(uri(1), footnote_range(0, 15, 19)),
            lsp_types::Location::new(uri(1), footnote_range(2, 0, 4)),
        ],
    );
}

#[test]
fn footnote_references_from_definition() {
    Fixture::with(indoc! {"
        Text.[^n] More.[^n]

        [^n]: note
        "})
    .references(
        uri(1).to_reference_params(2, 1, false),
        vec![
            lsp_types::Location::new(uri(1), footnote_range(0, 5, 9)),
            lsp_types::Location::new(uri(1), footnote_range(0, 15, 19)),
        ],
    );
}

fn footnote_range(line: u32, start: u32, end: u32) -> lsp_types::Range {
    lsp_types::Range::new(
        lsp_types::Position::new(line, start),
        lsp_types::Position::new(line, end),
    )
}
