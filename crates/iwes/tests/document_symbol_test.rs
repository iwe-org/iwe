#![allow(deprecated)]

use indoc::indoc;
use lsp_types::{
    DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse, Location, Position, Range,
    SymbolInformation, SymbolKind, TextDocumentIdentifier, request::DocumentSymbolRequest,
};

use crate::fixture::*;

fn params(key: u32) -> DocumentSymbolParams {
    DocumentSymbolParams {
        text_document: TextDocumentIdentifier { uri: uri(key) },
        work_done_progress_params: Default::default(),
        partial_result_params: Default::default(),
    }
}

fn lines(start: u32, end: u32) -> Range {
    Range::new(Position::new(start, 0), Position::new(end, 0))
}

fn symbol(name: &str, line: u32, end: u32, children: Vec<DocumentSymbol>) -> DocumentSymbol {
    DocumentSymbol {
        name: name.to_string(),
        detail: None,
        kind: SymbolKind::OBJECT,
        tags: None,
        deprecated: None,
        range: lines(line, end),
        selection_range: lines(line, line + 1),
        children: Some(children),
    }
}

fn info(name: &str, start: u32, end: u32, container: Option<&str>) -> SymbolInformation {
    SymbolInformation {
        name: name.to_string(),
        kind: SymbolKind::OBJECT,
        tags: None,
        deprecated: None,
        location: Location::new(uri(1), lines(start, end)),
        container_name: container.map(str::to_string),
    }
}

fn assert_symbols(fixture: Fixture, expected: Vec<DocumentSymbol>) {
    fixture.assert_response::<DocumentSymbolRequest>(
        params(1),
        Some(DocumentSymbolResponse::Nested(expected)),
    );
}

#[test]
fn lists_title_and_sections_in_document_order() {
    assert_symbols(
        Fixture::with(indoc! {"
            # Title

            Intro

            ## Section A

            Text A

            ### Sub A

            Text sub

            ## Section B

            Text B
        "}),
        vec![symbol(
            "Title",
            0,
            15,
            vec![
                symbol("Section A", 4, 11, vec![symbol("Sub A", 8, 11, vec![])]),
                symbol("Section B", 12, 15, vec![]),
            ],
        )],
    );
}

#[test]
fn lists_every_top_level_section() {
    assert_symbols(
        Fixture::with(indoc! {"
            # Title

            ## Section A

            # Second

            ## Section B

            Text
        "}),
        vec![
            symbol("Title", 0, 3, vec![symbol("Section A", 2, 3, vec![])]),
            symbol("Second", 4, 9, vec![symbol("Section B", 6, 9, vec![])]),
        ],
    );
}

#[test]
fn lists_headers_after_leading_content() {
    assert_symbols(
        Fixture::with(indoc! {"
            Intro

            # Title

            ## Section A

            Text
        "}),
        vec![symbol(
            "Title",
            2,
            7,
            vec![symbol("Section A", 4, 7, vec![])],
        )],
    );
}

#[test]
fn lists_deep_headers() {
    assert_symbols(
        Fixture::with(indoc! {"
            # Title

            ## Level 2

            ### Level 3

            #### Level 4

            ##### Level 5

            ###### Level 6
        "}),
        vec![symbol(
            "Title",
            0,
            11,
            vec![symbol(
                "Level 2",
                2,
                11,
                vec![symbol(
                    "Level 3",
                    4,
                    11,
                    vec![symbol(
                        "Level 4",
                        6,
                        11,
                        vec![symbol(
                            "Level 5",
                            8,
                            11,
                            vec![symbol("Level 6", 10, 11, vec![])],
                        )],
                    )],
                )],
            )],
        )],
    );
}

#[test]
fn returns_no_symbols_without_headers() {
    assert_symbols(
        Fixture::with(indoc! {"
            Text
        "}),
        vec![],
    );
}

#[test]
fn returns_no_symbols_for_unknown_document() {
    Fixture::with(indoc! {"
        # Title
    "})
    .assert_response::<DocumentSymbolRequest>(
        params(2),
        Some(DocumentSymbolResponse::Nested(vec![])),
    );
}

#[test]
fn lists_flat_symbols_for_clients_without_hierarchy() {
    Fixture::with_flat_document_symbols(indoc! {"
        # Title

        ## Section A

        ### Sub A

        # Second
    "})
    .assert_response::<DocumentSymbolRequest>(
        params(1),
        Some(DocumentSymbolResponse::Flat(vec![
            info("Title", 0, 5, None),
            info("Section A", 2, 5, Some("Title")),
            info("Sub A", 4, 5, Some("Section A")),
            info("Second", 6, 7, None),
        ])),
    );
}
