use indoc::indoc;

use crate::fixture::*;

#[test]
fn basic_prepare_rename() {
    assert_prepare_rename(
        indoc! {"
            [text text](key)
            "},
        "key",
    );
}

#[test]
fn prepare_rename_wiki_link() {
    Fixture::with(indoc! {"
        [[key]]
        "})
    .prepare_rename(
        uri(1).to_text_document_position_params(0, 0),
        prepare_rename_response(
            lsp_types::Range::new(
                lsp_types::Position::new(0, 2),
                lsp_types::Position::new(0, 5),
            ),
            "key".to_string(),
        ),
    );
}

#[test]
fn prepare_rename_wiki_link_piped() {
    Fixture::with(indoc! {"
        [[key|link text]]
        "})
    .prepare_rename(
        uri(1).to_text_document_position_params(0, 0),
        prepare_rename_response(
            lsp_types::Range::new(
                lsp_types::Position::new(0, 2),
                lsp_types::Position::new(0, 5),
            ),
            "key".to_string(),
        ),
    );
}

#[test]
fn basic_rename() {
    assert_rename(
        indoc! {"
            [link text](1)
            _
            # file 2
            "},
        indoc! {"
            [link text](new_name)
        "},
    );
}

#[test]
fn rename_to_an_existing_key() {
    assert_rename_error(
        indoc! {"
            [](1)
            _
            # file 2
            "},
        "The file name 2 is already taken",
        lsp_types::Position::new(0, 0),
        "2",
    );
}

#[test]
fn rename_both_references() {
    assert_rename(
        indoc! {"
            [first link](1)

            [second link](1)
            _
            # file 2
            "},
        indoc! {"
            [first link](new_name)

            [second link](new_name)
        "},
    );
}

#[test]
fn rename_updates_affected_files() {
    assert_rename_updates_second_file(
        indoc! {"
            [my link](1)
            _
            # file 2

            [another reference](1)
            "},
        indoc! {"
            [my link](new_name)
        "},
        indoc! {"
            # file 2

            [another reference](new_name)
        "},
    );
}

#[test]
fn rename_reference_edges() {
    assert_rename_at(
        indoc! {"
            # title

            [inline link](1) text
            "},
        indoc! {"
            # title

            [inline link](new_name) text
        "},
        lsp_types::Position::new(2, 0),
        "new_name",
    );
}

#[test]
fn rename_with_empty_link_text() {
    assert_rename(
        indoc! {"
            [](1)
            _
            # file 2
            "},
        indoc! {"
            [](new_name)
        "},
    );
}

#[test]
fn rename_link_to_nonexistent_file_returns_no_edit() {
    let fixture = Fixture::with_documents(vec![("test", "[Another section](missing)\n")]);

    let actual = fixture.send_request::<lsp_types::request::Rename>(
        uri_from("test").to_rename_params(0, 18, "renamed".to_string()),
    );

    assert_eq!(actual, serde_json::Value::Null);
}

#[test]
fn rename_in_subdirectory_preserves_content() {
    let fixture =
        Fixture::with_documents(vec![("sub/one", "[two](two)\n"), ("sub/two", "# two\n")]);

    fixture.rename(
        uri_from("sub/one").to_rename_params(0, 0, "three".to_string()),
        vec![
            uri_from("sub/one").to_edit("[two](three)\n"),
            uri_from("sub/two").to_delete_file(),
            uri_from("sub/three").to_create_file(),
            uri_from("sub/three").to_edit_with_range(
                "# two\n",
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

fn assert_prepare_rename(source: &str, _: &str) {
    Fixture::with(source).prepare_rename(
        uri(1).to_text_document_position_params(0, 0),
        prepare_rename_response(
            lsp_types::Range::new(
                lsp_types::Position::new(0, 12),
                lsp_types::Position::new(0, 15),
            ),
            "key".to_string(),
        ),
    );
}
fn assert_rename(source: &str, expected: &str) {
    assert_rename_at(source, expected, lsp_types::Position::new(0, 0), "new_name");
}

fn assert_rename_at(source: &str, expected: &str, position: lsp_types::Position, new_name: &str) {
    let new_uri = uri_from(new_name);

    Fixture::with(source).rename(
        uri(1).to_rename_params(position.line, position.character, new_name.to_string()),
        vec![
            uri(1).to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                expected,
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

fn assert_rename_error(
    source: &str,
    expected: &str,
    position: lsp_types::Position,
    new_name: &str,
) {
    Fixture::with(source).rename_err(
        uri(1).to_rename_params(position.line, position.character, new_name.to_string()),
        response_error(1, expected.to_string()),
    );
}

fn assert_rename_updates_second_file(source: &str, expected1: &str, expected2: &str) {
    let new_uri = uri_from("new_name");

    Fixture::with(source).rename(
        uri(1).to_rename_params(0, 0, "new_name".to_string()),
        vec![
            uri(2).to_edit(expected2),
            uri(1).to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                expected1,
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

#[test]
fn rename_to_a_key_outside_the_workspace() {
    assert_rename_error(
        indoc! {"
            [](1)
            _
            # file 2
            "},
        "The file name ../outside would leave the workspace",
        lsp_types::Position::new(0, 0),
        "../outside",
    );
}

#[test]
fn rename_to_a_parent_key_that_stays_inside_the_workspace() {
    let new_uri = uri_from("top");

    Fixture::with_documents(vec![("notes/a", "[link](b)\n"), ("notes/b", "# b\n")]).rename(
        uri_from("notes/a").to_rename_params(0, 0, "../top".to_string()),
        vec![
            uri_from("notes/a").to_edit("[link](../top)\n"),
            uri_from("notes/b").to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                "# b\n",
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

#[test]
fn rename_to_another_folder_skips_unchanged_wiki_links() {
    let new_uri = uri_from("b/target");

    Fixture::with_documents(vec![
        ("first", "[[target]]\n"),
        ("second", "text [[target]]\n"),
        ("a/target", "# target\n"),
    ])
    .rename(
        uri_from("first").to_rename_params(0, 2, "b/target".to_string()),
        vec![
            uri_from("a/target").to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                "# target\n",
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

#[test]
fn rename_wiki_link_to_new_file_name_rewrites_backlinks() {
    let new_uri = uri_from("a/renamed");

    Fixture::with_documents(vec![
        ("first", "[[target]]\n"),
        ("second", "text [[target]]\n"),
        ("a/target", "# target\n"),
    ])
    .rename(
        uri_from("first").to_rename_params(0, 2, "a/renamed".to_string()),
        vec![
            uri_from("first").to_edit("[[renamed]]\n"),
            uri_from("second").to_edit("text [[renamed]]\n"),
            uri_from("a/target").to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                "# target\n",
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

#[test]
fn rename_wiki_link_keeps_fragment() {
    let new_uri = uri_from("a/renamed");

    Fixture::with_documents(vec![
        ("first", "[[target#section]]\n"),
        ("second", "text [[target#section|alias]]\n"),
        ("a/target", "# target\n"),
    ])
    .rename(
        uri_from("first").to_rename_params(0, 2, "a/renamed".to_string()),
        vec![
            uri_from("first").to_edit("[[renamed#section]]\n"),
            uri_from("second").to_edit("text [[renamed#section|alias]]\n"),
            uri_from("a/target").to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                "# target\n",
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

#[test]
fn case_only_rename_deletes_before_creating() {
    let new_uri = uri_from("Note");

    Fixture::with_documents(vec![("index", "[Note](note)\n"), ("note", "# Note\n")]).rename(
        uri_from("index").to_rename_params(0, 0, "Note".to_string()),
        vec![
            uri_from("index").to_edit("[Note](Note)\n"),
            uri_from("note").to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                "# Note\n",
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

#[test]
fn rename_wiki_link_from_a_subfolder_resolves_the_name_from_the_workspace_root() {
    let new_uri = uri_from("a/renamed");

    Fixture::with_documents(vec![
        ("notes/first", "[[target]]\n"),
        ("a/target", "# target\n"),
    ])
    .rename(
        uri_from("notes/first").to_rename_params(0, 2, "a/renamed".to_string()),
        vec![
            uri_from("notes/first").to_edit("[[renamed]]\n"),
            uri_from("a/target").to_delete_file(),
            new_uri.clone().to_create_file(),
            new_uri.to_edit_with_range(
                "# target\n",
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 0),
                    lsp_types::Position::new(0, 0),
                ),
            ),
        ]
        .to_workspace_edit(),
    );
}

#[test]
fn rename_to_an_empty_name() {
    assert_rename_error(
        indoc! {"
            [](2)
            _
            # file 2
            "},
        "The file name cannot be empty",
        lsp_types::Position::new(0, 0),
        "",
    );
}

#[test]
fn prepare_rename_footnote_reference() {
    Fixture::with(indoc! {"
        Text.[^n] More.[^n]

        [^n]: note
        "})
    .prepare_rename(
        uri(1).to_text_document_position_params(0, 6),
        prepare_rename_response(
            lsp_types::Range::new(
                lsp_types::Position::new(0, 7),
                lsp_types::Position::new(0, 8),
            ),
            "n".to_string(),
        ),
    );
}

#[test]
fn rename_footnote_rewrites_definition_and_references() {
    let edit = |line: u32, start: u32, end: u32| lsp_types::TextEdit {
        range: lsp_types::Range::new(
            lsp_types::Position::new(line, start),
            lsp_types::Position::new(line, end),
        ),
        new_text: "note".to_string(),
    };
    Fixture::with(indoc! {"
        Text.[^n] More.[^n]

        [^n]: note
        "})
    .rename(
        uri(1).to_rename_params(2, 1, "note".to_string()),
        lsp_types::WorkspaceEdit {
            changes: Some(std::collections::HashMap::from([(
                uri(1),
                vec![edit(0, 7, 8), edit(0, 17, 18), edit(2, 2, 3)],
            )])),
            document_changes: None,
            change_annotations: None,
        },
    );
}

#[test]
fn rename_footnote_to_taken_label_is_rejected() {
    assert_rename_error(
        indoc! {"
            Text.[^n] More.[^m]

            [^n]: first

            [^m]: second
            "},
        "The footnote label m is already taken",
        lsp_types::Position::new(0, 6),
        "m",
    );
}

#[test]
fn rename_footnote_to_empty_label_is_rejected() {
    assert_rename_error(
        indoc! {"
            Text.[^n]

            [^n]: note
            "},
        "The footnote label cannot be empty",
        lsp_types::Position::new(0, 6),
        "",
    );
}

#[test]
fn rename_footnote_to_label_with_space_is_rejected() {
    assert_rename_error(
        indoc! {"
            Text.[^n]

            [^n]: note
            "},
        "The footnote label first second cannot contain whitespace or brackets",
        lsp_types::Position::new(0, 6),
        "first second",
    );
}
