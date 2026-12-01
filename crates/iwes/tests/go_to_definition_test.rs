use diwe::config::MarkdownOptions;
use indoc::indoc;
use lsp_types::{GotoDefinitionResponse, Location, Position, Range};

use crate::fixture::*;

#[test]
fn no_definition() {
    Fixture::new().go_to_definition(
        uri(1).to_goto_definition_params(0, 0),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition() {
    Fixture::with(indoc! {"
            # test

            [test](link)

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 0),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_with_empty_frontmatter() {
    Fixture::with(indoc! {"
            ---
            ---
            # test

            [test](link)

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(4, 0),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_in_paragraph() {
    Fixture::with(indoc! {"
            # test

            text [test](link) text

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 5),
        goto_definition_response_single(file_uri("link.md")),
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 17),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition_in_paragraph_wiki_link() {
    Fixture::with(indoc! {"
            # test

            text [[link]] text

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 5),
        goto_definition_response_single(file_uri("link.md")),
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 17),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition_in_paragraph_wiki_link_with_space() {
    Fixture::with(indoc! {"
            # test

            text [[link to something]] text

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 9),
        goto_definition_response_single(file_uri("link%20to%20something.md")),
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 2),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition_in_paragraph_piped_wiki_link() {
    Fixture::with(indoc! {"
            # test

            text [[link|title]] text

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 7),
        goto_definition_response_single(file_uri("link.md")),
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 1),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition_in_list() {
    Fixture::with(indoc! {"
            # test

            - [test](link)

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 5),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_in_nested_list() {
    Fixture::with(indoc! {"
            # test

            - list
              - item
              - [test](link)

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(4, 8),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_with_md_extension() {
    Fixture::with_options(
        indoc! {"
            # test

            [test](link.md)

            "},
        MarkdownOptions {
            refs_extension: ".md".to_string(),
            ..Default::default()
        },
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 0),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_with_relative_path() {
    Fixture::with_documents(vec![("d/1", "[](2)")]).go_to_definition(
        uri_from("d/1").to_goto_definition_params(0, 0),
        goto_definition_response_single(file_uri("d/2.md")),
    );
}

#[test]
fn definition_external_https_url() {
    Fixture::with(indoc! {"
            # test

            [example](https://example.com)

            "})
    .go_to_definition_external(
        uri(1).to_goto_definition_params(2, 5),
        "https://example.com",
    );
}

#[test]
fn definition_external_http_url() {
    Fixture::with(indoc! {"
            # test

            [example](http://example.com)

            "})
    .go_to_definition_external(uri(1).to_goto_definition_params(2, 5), "http://example.com");
}

#[test]
fn definition_external_mailto_url() {
    Fixture::with(indoc! {"
            # test

            [email](mailto:test@example.com)

            "})
    .go_to_definition_external(
        uri(1).to_goto_definition_params(2, 5),
        "mailto:test@example.com",
    );
}

#[test]
fn definition_bare_https_url() {
    Fixture::with(indoc! {"
            # test

            Check out https://example.com for more

            "})
    .go_to_definition_external(
        uri(1).to_goto_definition_params(2, 15),
        "https://example.com",
    );
}

#[test]
fn definition_bare_http_url() {
    Fixture::with(indoc! {"
            # test

            Visit http://example.org today

            "})
    .go_to_definition_external(
        uri(1).to_goto_definition_params(2, 10),
        "http://example.org",
    );
}

#[test]
fn definition_bare_mailto_url() {
    Fixture::with(indoc! {"
            # test

            Contact mailto:test@example.com

            "})
    .go_to_definition_external(
        uri(1).to_goto_definition_params(2, 15),
        "mailto:test@example.com",
    );
}

#[test]
fn definition_wiki_link_after_multibyte_text() {
    Fixture::with_documents(vec![
        ("1", "- \u{03B1}\u{03B2}\u{03B3}[[link]]\n"),
        ("link", "# target\n"),
    ])
    .go_to_definition(
        uri(1).to_goto_definition_params(0, 5),
        goto_definition_response_single(file_uri("link.md")),
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(0, 2),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition_wiki_link_after_astral_text() {
    Fixture::with_documents(vec![("1", "- \u{1F5FA}[[link]]\n"), ("link", "# target\n")])
        .go_to_definition(
            uri(1).to_goto_definition_params(0, 11),
            goto_definition_response_single(file_uri("link.md")),
        )
        .go_to_definition(
            uri(1).to_goto_definition_params(0, 3),
            goto_definition_response_empty(),
        );
}

#[test]
fn definition_markdown_link_after_multibyte_text() {
    Fixture::with_documents(vec![
        ("1", "\u{03B1}\u{03B2} [test](link)\n"),
        ("link", "# target\n"),
    ])
    .go_to_definition(
        uri(1).to_goto_definition_params(0, 4),
        goto_definition_response_single(file_uri("link.md")),
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(0, 1),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition_bare_url_after_multibyte_text() {
    Fixture::with_documents(vec![("1", "\u{03B1}\u{03B2} https://example.com\n")])
        .go_to_definition_external(
            uri(1).to_goto_definition_params(0, 5),
            "https://example.com",
        );
}

#[test]
fn definition_in_table_wiki_link() {
    Fixture::with(indoc! {"
            # test

            | a | b |
            | -- | -- |
            | [[link]] | text |

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(4, 4),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_in_table_markdown_link() {
    Fixture::with(indoc! {"
            # test

            | a | b |
            | -- | -- |
            | [text](link) | other |

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(4, 5),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_wiki_link_resolves_target_in_another_directory() {
    Fixture::with_documents(vec![
        ("first/note", "[[target]]\n"),
        ("second/target", "# target\n"),
    ])
    .go_to_definition(
        uri_from("first/note").to_goto_definition_params(0, 3),
        goto_definition_response_single(file_uri("second/target.md")),
    );
}

#[test]
fn definition_markdown_link_resolves_relative_to_current_directory() {
    Fixture::with_documents(vec![
        ("first/note", "[t](target)\n"),
        ("first/target", "# sibling\n"),
        ("second/target", "# other\n"),
    ])
    .go_to_definition(
        uri_from("first/note").to_goto_definition_params(0, 1),
        goto_definition_response_single(file_uri("first/target.md")),
    );
}

#[test]
fn definition_wiki_link_ambiguous_basename_prefers_fewest_segments() {
    Fixture::with_documents(vec![
        ("first/note", "[[target]]\n"),
        ("target", "# root\n"),
        ("deep/dir/target", "# deep\n"),
    ])
    .go_to_definition(
        uri_from("first/note").to_goto_definition_params(0, 3),
        goto_definition_response_single(file_uri("target.md")),
    );
}

#[test]
fn definition_in_table_header_wiki_link() {
    Fixture::with(indoc! {"
            # test

            | [[link]] | b |
            | -- | -- |
            | a | text |

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 4),
        goto_definition_response_single(file_uri("link.md")),
    );
}

#[test]
fn definition_of_a_link_outside_the_workspace_is_empty() {
    Fixture::with(indoc! {"
            # test

            [test](../outside)

            "})
    .go_to_definition(
        uri(1).to_goto_definition_params(2, 0),
        goto_definition_response_empty(),
    );
}

#[test]
fn definition_of_a_parent_link_inside_the_workspace() {
    Fixture::with_documents(vec![("notes/a", "[link](../top)\n"), ("top", "# top\n")])
        .go_to_definition(
            uri_from("notes/a").to_goto_definition_params(0, 0),
            goto_definition_response_single(file_uri("top.md")),
        );
}

#[test]
fn footnote_reference_goes_to_definition() {
    Fixture::with(indoc! {"
        Text.[^n] More.[^n]

        [^n]: note
        "})
    .go_to_definition(
        uri(1).to_goto_definition_params(0, 16),
        GotoDefinitionResponse::Scalar(Location::new(
            uri(1),
            Range::new(Position::new(2, 0), Position::new(2, 4)),
        )),
    );
}

#[test]
fn footnote_reference_without_definition_has_no_definition() {
    Fixture::with_options(
        indoc! {"
            Text.[^n]
            "},
        MarkdownOptions::default(),
    )
    .go_to_definition(
        uri(1).to_goto_definition_params(0, 6),
        goto_definition_response_empty(),
    );
}
