use std::time::SystemTime;

use chrono::{Local, TimeZone};
use diwe::config::{ActionDefinition, Configuration, Extract, LinkType};
use indoc::indoc;
use liwe::state::from_indoc;

use crate::fixture::*;

#[test]
fn extract_single_top_level_title() {
    assert_extracted(
        indoc! {"
            # test

            text
            "},
        0,
        indoc! {"
            [test](2)
            "},
        indoc! {"
            # test

            text
        "},
    );
}

#[test]
fn extract_second_top_level_heading() {
    assert_extracted(
        indoc! {"
            # first

            text

            # second

            other
            "},
        4,
        indoc! {"
            [second](2)

            # first

            text
            "},
        indoc! {"
            # second

            other
        "},
    );
}

#[test]
fn extract_top_level_heading_without_title() {
    assert_extracted(
        indoc! {"
            ## first

            text

            ## second
            "},
        0,
        indoc! {"
            [first](2)

            ## second
            "},
        indoc! {"
            # first

            text
        "},
    );
}

#[test]
fn extract_top_level_heading_with_parent_title_template() {
    Fixture::with_config(
        indoc! {"
            # Parent

            # Child
            "},
        create_extract_config("{{parent.title}}-{{title}}", None),
    )
    .code_action(
        uri(1).to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("Parent-Child").to_create_file(),
            uri_from("Parent-Child").to_edit("# Child\n"),
            uri(1).to_edit("[Child](Parent-Child)\n\n# Parent\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn no_action_on_list() {
    assert_no_action(
        indoc! {"
            - test
            "},
        0,
    );
}

#[test]
fn extract_section() {
    assert_extracted(
        indoc! {"
            # test

            ## test2
            "},
        2,
        indoc! {"
            # test

            [test2](2)
            "},
        indoc! {"
            # test2
        "},
    );
}

#[test]
fn extract_section_wiki_link() {
    assert_extracted_wiki(
        indoc! {"
            # test

            ## test2
            "},
        2,
        indoc! {"
            # test

            [[2]]
            "},
        indoc! {"
            # test2
        "},
    );
}

#[test]
fn extract_helix_section() {
    assert_extracted_helix(
        indoc! {"
            # test

            ## test2
            "},
        2,
        indoc! {"
            # test

            [test2](2)
            "},
        indoc! {"
            # test2
        "},
    );
}

#[test]
fn extract_middle_section_test() {
    assert_extracted(
        indoc! {"
            # test

            ## test1

            ## test2

            ## test3
        "},
        4,
        indoc! {"
            # test

            [test2](2)

            ## test1

            ## test3
            "},
        indoc! {"
            # test2
        "},
    );
}

#[test]
fn extract_middle_section_wiki_link() {
    assert_extracted_wiki(
        indoc! {"
            # test

            ## test1

            ## test2

            ## test3
        "},
        4,
        indoc! {"
            # test

            [[2]]

            ## test1

            ## test3
            "},
        indoc! {"
            # test2
        "},
    );
}

#[test]
fn extract_after_list() {
    assert_extracted(
        indoc! {"
            # test

            - item1

            ## test2

            - item2
            "},
        4,
        indoc! {"
            # test

            - item1

            [test2](2)
            "},
        indoc! {"
            # test2

            - item2
        "},
    );
}

#[test]
fn extract_after_para() {
    assert_extracted(
        indoc! {"
            # test

            para1

            ## test2
            "},
        4,
        indoc! {"
            # test

            para1

            [test2](2)
            "},
        indoc! {"
            # test2
        "},
    );
}

#[test]
fn extract_third_level_section_test() {
    assert_extracted(
        indoc! {"
            # test

            ## test2

            ### test3
            "},
        4,
        indoc! {"
            # test

            ## test2

            [test3](2)
            "},
        indoc! {"
            # test3
        "},
    );
}

#[test]
fn extract_one_of_sub_level_section() {
    assert_extracted(
        indoc! {"
            # test

            para

            ## test2

            - item

            ## test3

            - item
            "},
        4,
        indoc! {"
            # test

            para

            [test2](2)

            ## test3

            - item
            "},
        indoc! {"
            # test2

            - item
        "},
    );
}

#[test]
fn test_extracted_relative() {
    let config = extract_config();
    Fixture::with_options_and_client(
        vec![("d/1".to_string(), "# test\n\n## target".to_string())]
            .into_iter()
            .collect(),
        config,
        "",
        None,
    )
    .code_action(
        uri_from("d/1").to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("d/2").to_create_file(),
            uri_from("d/2").to_edit("# target\n"),
            uri_from("d/1").to_edit("# test\n\n[target](2)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_date_template() {
    assert_extracted_with_date_template(
        indoc! {"
            # test

            ## target_section
            "},
        2,
        indoc! {"
            # test

            [target_section]({{today}})
            "},
        indoc! {"
            # target_section
        "},
    );
}

#[test]
fn extract_section_keeps_levels_inside_it() {
    assert_extracted(
        indoc! {"
            ## test

            #### test2

            para

            ###### test3
            "},
        2,
        indoc! {"
            ## test

            [test2](2)
            "},
        indoc! {"
            # test2

            para

            ### test3
        "},
    );
}

#[test]
fn extract_section_takes_header_nested_under_it() {
    assert_extracted(
        indoc! {"
            # test

            ### test2

            ## test3

            ### test4
            "},
        4,
        indoc! {"
            # test

            [test3](2)

            ### test2
            "},
        indoc! {"
            # test3

            ## test4
        "},
    );
}

fn assert_extracted(source: &str, line: u32, target: &str, extracted: &str) {
    Fixture::with_config(source, extract_config()).code_action(
        uri(1).to_code_action_params(line, "custom.extract"),
        vec![
            uri(2).to_create_file(),
            uri(2).to_edit(extracted),
            uri(1).to_edit(target),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

fn assert_extracted_wiki(source: &str, line: u32, target: &str, extracted: &str) {
    Fixture::with_config(
        source,
        create_extract_config("{{id}}", Some(LinkType::WikiLink)),
    )
    .code_action(
        uri(1).to_code_action_params(line, "custom.extract"),
        vec![
            uri(2).to_create_file(),
            uri(2).to_edit(extracted),
            uri(1).to_edit(target),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

fn assert_extracted_helix(source: &str, line: u32, target: &str, extracted: &str) {
    Fixture::with_options_and_client(from_indoc(source), extract_config(), "helix", None)
        .code_action(
            uri(1).to_code_action_params(line, "custom.extract"),
            vec![
                uri(2).to_create_file(),
                uri(2).to_edit(extracted),
                uri(1).to_edit(target),
            ]
            .to_workspace_edit()
            .to_code_action("Extract section", "custom.extract"),
        );
}

#[test]
fn extract_section_with_simple_key_collision() {
    let mut files = std::collections::HashMap::new();
    files.insert(
        "1".to_string(),
        indoc! {"
        # test

        ## target_section
    "}
        .to_string(),
    );
    files.insert("extracted".to_string(), "# existing content\n".to_string());

    Fixture::with_options_and_client(files, create_extract_config("extracted", None), "", None)
        .code_action(
            uri(1).to_code_action_params(2, "custom.extract"),
            vec![
                uri_from("extracted-1").to_create_file(),
                uri_from("extracted-1").to_edit("# target_section\n"),
                uri(1).to_edit("# test\n\n[target_section](extracted-1)\n"),
            ]
            .to_workspace_edit()
            .to_code_action("Extract section", "custom.extract"),
        );
}

#[test]
fn extract_section_with_multiple_simple_collisions() {
    let mut files = std::collections::HashMap::new();
    files.insert(
        "1".to_string(),
        indoc! {"
        # test

        ## target_section
    "}
        .to_string(),
    );
    files.insert("extracted".to_string(), "# existing content\n".to_string());
    files.insert(
        "extracted-1".to_string(),
        "# existing content 1\n".to_string(),
    );
    files.insert(
        "extracted-2".to_string(),
        "# existing content 2\n".to_string(),
    );

    Fixture::with_options_and_client(files, create_extract_config("extracted", None), "", None)
        .code_action(
            uri(1).to_code_action_params(2, "custom.extract"),
            vec![
                uri_from("extracted-3").to_create_file(),
                uri_from("extracted-3").to_edit("# target_section\n"),
                uri(1).to_edit("# test\n\n[target_section](extracted-3)\n"),
            ]
            .to_workspace_edit()
            .to_code_action("Extract section", "custom.extract"),
        );
}

fn fixed_now() -> SystemTime {
    Local
        .with_ymd_and_hms(2026, 3, 27, 14, 30, 0)
        .unwrap()
        .into()
}

fn assert_extracted_with_date_template(source: &str, line: u32, target: &str, extracted: &str) {
    let target_with_date = target.replace("{{today}}", "2026-03-27");

    Fixture::with_config_and_now(
        source,
        create_extract_config("{{today}}", None),
        fixed_now(),
    )
    .code_action(
        uri(1).to_code_action_params(line, "custom.extract"),
        vec![
            uri_from("2026-03-27").to_create_file(),
            uri_from("2026-03-27").to_edit(extracted),
            uri(1).to_edit(&target_with_date),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

fn assert_no_action(source: &str, line: u32) {
    Fixture::with_config(source, extract_config())
        .no_code_action(uri(1).to_code_action_params(line, "custom.extract"));
}

#[test]
fn extract_section_with_title_template() {
    Fixture::with_config(
        indoc! {"
            # ParentSection

            ## Target Section
            "},
        create_extract_config("{{title}}", None),
    )
    .code_action(
        uri(1).to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("Target%20Section").to_create_file(),
            uri_from("Target%20Section").to_edit("# Target Section\n"),
            uri(1).to_edit("# ParentSection\n\n[Target Section](<Target Section>)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_parent_title_template() {
    Fixture::with_config(
        indoc! {"
            # Parent

            ## Child
            "},
        create_extract_config("{{parent.title}}-{{title}}", None),
    )
    .code_action(
        uri(1).to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("Parent-Child").to_create_file(),
            uri_from("Parent-Child").to_edit("# Child\n"),
            uri(1).to_edit("# Parent\n\n[Child](Parent-Child)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_special_characters_in_title() {
    Fixture::with_config(
        indoc! {"
            # Document

            ## Target/With*Special:Chars
            "},
        create_extract_config("{{title}}", None),
    )
    .code_action(
        uri(1).to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("TargetWithSpecialChars").to_create_file(),
            uri_from("TargetWithSpecialChars").to_edit("# Target/With*Special:Chars\n"),
            uri(1).to_edit("# Document\n\n[Target/With*Special:Chars](TargetWithSpecialChars)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_source_title_template() {
    let mut files = std::collections::HashMap::new();
    files.insert(
        "source-document".to_string(),
        indoc! {"
            # Source Document Title

            ## Target Section
            "}
        .to_string(),
    );

    Fixture::with_options_and_client(files, create_extract_config("{{source.title}}-{{title}}", None), "", None)
        .code_action(
            uri_from("source-document").to_code_action_params(2, "custom.extract"),
            vec![
                uri_from("Source%20Document%20Title-Target%20Section").to_create_file(),
                uri_from("Source%20Document%20Title-Target%20Section").to_edit("# Target Section\n"),
                uri_from("source-document").to_edit(
                    "# Source Document Title\n\n[Target Section](<Source Document Title-Target Section>)\n",
                ),
            ]
            .to_workspace_edit()
            .to_code_action("Extract section", "custom.extract"),
        );
}

#[test]
fn extract_section_with_source_template() {
    let mut files = std::collections::HashMap::new();
    files.insert(
        "docs/guide".to_string(),
        indoc! {"
            # User Guide

            ## Installation
            "}
        .to_string(),
    );

    Fixture::with_options_and_client(
        files,
        create_extract_config("{{source.file}}-{{title}}", None),
        "",
        None,
    )
    .code_action(
        uri_from("docs/guide").to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("docs/guide-Installation").to_create_file(),
            uri_from("docs/guide-Installation").to_edit("# Installation\n"),
            uri_from("docs/guide").to_edit("# User Guide\n\n[Installation](guide-Installation)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_path_template() {
    let mut files = std::collections::HashMap::new();
    files.insert(
        "docs/tutorial/basics".to_string(),
        indoc! {"
            # Basic Tutorial

            ## Getting Started
            "}
        .to_string(),
    );

    Fixture::with_options_and_client(
        files,
        create_extract_config("extracted-{{title}}", None),
        "",
        None,
    )
    .code_action(
        uri_from("docs/tutorial/basics").to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("docs/tutorial/extracted-Getting%20Started").to_create_file(),
            uri_from("docs/tutorial/extracted-Getting%20Started").to_edit("# Getting Started\n"),
            uri_from("docs/tutorial/basics")
                .to_edit("# Basic Tutorial\n\n[Getting Started](<extracted-Getting Started>)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_slug_template() {
    Fixture::with_config(
        indoc! {"
            # Document

            ## Target/With*Special:Chars
            "},
        create_extract_config("{{slug}}", None),
    )
    .code_action(
        uri(1).to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("target-with-special-chars").to_create_file(),
            uri_from("target-with-special-chars").to_edit("# Target/With*Special:Chars\n"),
            uri(1)
                .to_edit("# Document\n\n[Target/With*Special:Chars](target-with-special-chars)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_parent_slug_template() {
    Fixture::with_config(
        indoc! {"
            # Parent/With*Special:Chars

            ## Child Section
            "},
        create_extract_config("{{parent.slug}}-{{slug}}", None),
    )
    .code_action(
        uri(1).to_code_action_params(2, "custom.extract"),
        vec![
            uri_from("parent-with-special-chars-child-section").to_create_file(),
            uri_from("parent-with-special-chars-child-section").to_edit("# Child Section\n"),
            uri(1).to_edit("# Parent/With*Special:Chars\n\n[Child Section](parent-with-special-chars-child-section)\n"),
        ]
        .to_workspace_edit()
        .to_code_action("Extract section", "custom.extract"),
    );
}

#[test]
fn extract_section_with_source_slug_template() {
    let mut files = std::collections::HashMap::new();
    files.insert(
        "user-guide-manual".to_string(),
        indoc! {"
            # User Guide & Manual

            ## Installation Section
            "}
        .to_string(),
    );

    Fixture::with_options_and_client(files, create_extract_config("{{source.slug}}-{{slug}}", None), "", None)
        .code_action(
            uri_from("user-guide-manual").to_code_action_params(2, "custom.extract"),
            vec![
                uri_from("user-guide-manual-installation-section").to_create_file(),
                uri_from("user-guide-manual-installation-section").to_edit("# Installation Section\n"),
                uri_from("user-guide-manual").to_edit(
                    "# User Guide & Manual\n\n[Installation Section](user-guide-manual-installation-section)\n",
                ),
            ]
            .to_workspace_edit()
            .to_code_action("Extract section", "custom.extract"),
        );
}

fn create_extract_config(key_template: &str, link_type: Option<LinkType>) -> Configuration {
    let mut config = Configuration::default();
    config.actions.insert(
        "extract".to_string(),
        ActionDefinition::Extract(Extract {
            title: "Extract section".to_string(),
            link_type,
            key_template: key_template.to_string(),
        }),
    );
    config
}

fn extract_config() -> Configuration {
    create_extract_config("{{id}}", None)
}
