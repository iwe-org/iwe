use indoc::indoc;
use liwe::graph::Graph;
use liwe::graph::GraphContext;
use liwe::model::config::{DjotOptions, FormatOptions, MarkdownOptions};
use liwe::model::node::NodeIter;
use liwe::model::Key;
use liwe::query::block_update::plan_and_apply;
use liwe::query::{execute, parse_operation, Operation, OperationKind, Outcome};
use liwe::state::{from_indoc, to_indoc};
use pretty_assertions::assert_str_eq;

fn assert_update(docs: &str, yaml: &str, expected: &str) {
    assert_update_with(MarkdownOptions::default().into(), docs, yaml, expected);
}

fn assert_update_with(options: FormatOptions, docs: &str, yaml: &str, expected: &str) {
    let state = from_indoc(docs);
    let graph = Graph::import(&state, options, None);
    let op = parse_operation(yaml, OperationKind::Update).expect("operation parses");
    match execute(&op, &graph).expect("update succeeds") {
        Outcome::Update { changes, .. } => {
            let mut new_state = graph.export();
            for (key, markdown) in changes {
                new_state.insert(key.to_string(), markdown);
            }
            assert_str_eq!(expected, to_indoc(&new_state));
        }
        other => panic!("expected Update, got {:?}", other),
    }
}

fn update_changes(docs: &str, yaml: &str) -> (usize, Vec<(String, String)>) {
    let state = from_indoc(docs);
    let graph = Graph::import(&state, MarkdownOptions::default(), None);
    let op = parse_operation(yaml, OperationKind::Update).expect("operation parses");
    match execute(&op, &graph).expect("update succeeds") {
        Outcome::Update { matched, changes } => (
            matched,
            changes
                .into_iter()
                .map(|(key, markdown)| (key.to_string(), markdown))
                .collect(),
        ),
        other => panic!("expected Update, got {:?}", other),
    }
}

fn update_err(docs: &str, yaml: &str) -> String {
    let state = from_indoc(docs);
    let graph = Graph::import(&state, MarkdownOptions::default(), None);
    let op = parse_operation(yaml, OperationKind::Update).expect("operation parses");
    match execute(&op, &graph) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("expected evaluation error"),
    }
}

fn parse_err(yaml: &str) -> String {
    parse_operation(yaml, OperationKind::Update)
        .expect_err("expected parse error")
        .to_string()
}

#[test]
fn delete_footnote_keeps_references_as_text() {
    assert_update(
        indoc! {"
            # Doc

            Text.[^n]

            [^n]: note
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $footnote: {}
        "},
        indoc! {"
            # Doc

            Text.[^n]
        "},
    );
}

#[test]
fn insert_lone_link_inside_footnote_is_inline_reference() {
    let docs = indoc! {"
        Text.[^n]

        [^n]: First.
        _
        # Target
    "};
    let yaml = indoc! {"
        filter: { $key: '1' }
        update:
          $insertAfter:
            $paragraph: { $text: First. }
            content: '[Target](2)'
    "};
    let graph = Graph::import(&from_indoc(docs), MarkdownOptions::default(), None);
    let Operation::Update(op) = parse_operation(yaml, OperationKind::Update).expect("parses")
    else {
        panic!("expected update operation");
    };
    let trees = plan_and_apply(&graph, &[Key::name("1")], &op.update.block_ops).expect("applies");
    let updated = trees.get(&Key::name("1")).expect("updated tree");

    let markdown = updated
        .iter()
        .to_text("", &MarkdownOptions::default().into());
    assert_str_eq!(
        indoc! {"
            Text.[^n]

            [^n]: First.

                [Target](2)
        "},
        markdown
    );

    let mut reloaded = graph.export();
    reloaded.insert("1".to_string(), markdown);
    let reloaded = Graph::import(&reloaded, MarkdownOptions::default(), None);
    assert_eq!(updated, &(&reloaded).collect(&Key::name("1")));
}

#[test]
fn delete_paragraph() {
    assert_update(
        indoc! {"
            # Doc

            keep

            drop
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $paragraph: { $text: drop }
        "},
        indoc! {"
            # Doc

            keep
        "},
    );
}

#[test]
fn delete_empty_predicate_clears_body() {
    assert_update(
        indoc! {"
            # Doc

            para
        "},
        indoc! {"
            filter: {}
            update:
              $delete: {}
        "},
        "",
    );
}

#[test]
fn replace_text_edits_header() {
    assert_update(
        indoc! {"
            # Doc

            ## Q3 Milestones

            Ship it
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $header: Q3 Milestones
                from: Q3 Milestones
                to: Q3 2026 Milestones
                expect: 1
        "},
        indoc! {"
            # Doc

            ## Q3 2026 Milestones

            Ship it
        "},
    );
}

#[test]
fn replace_text_without_from_rewrites_whole_header() {
    assert_update(
        indoc! {"
            # Doc

            ## Goals

            Ship it
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $header: Goals
                to: Aims
                expect: 1
        "},
        indoc! {"
            # Doc

            ## Aims

            Ship it
        "},
    );
}

#[test]
fn replace_text_without_from_rewrites_paragraph() {
    assert_update(
        indoc! {"
            # Doc

            The Q3 target is 100 units.
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $paragraph: {}
                to: The Q4 target is 250 units.
        "},
        indoc! {"
            # Doc

            The Q4 target is 250 units.
        "},
    );
}

#[test]
fn replace_text_without_from_still_rejects_no_own_text() {
    let err = update_err(
        indoc! {"
            # Doc

            - a
            - b
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $list: {}
                to: x
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replaceText target has no editable own text
              1 › \"- a\""}
    );
}

#[test]
fn replace_block() {
    assert_update(
        indoc! {"
            # Doc

            old
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $paragraph: old
                content: new
        "},
        indoc! {"
            # Doc

            new
        "},
    );
}

#[test]
fn insert_before_and_after() {
    assert_update(
        indoc! {"
            # Doc

            anchor
        "},
        indoc! {"
            filter: {}
            update:
              $insertBefore:
                $paragraph: anchor
                content: before
        "},
        indoc! {"
            # Doc

            before

            anchor
        "},
    );
}

#[test]
fn insert_after_sibling() {
    assert_update(
        indoc! {"
            # Doc

            anchor
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $paragraph: anchor
                content: after
        "},
        indoc! {"
            # Doc

            anchor

            after
        "},
    );
}

#[test]
fn delete_section_removes_subtree() {
    assert_update(
        indoc! {"
            # Doc

            ## Keep

            k

            ## Drop

            d
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $section: Drop
        "},
        indoc! {"
            # Doc

            ## Keep

            k
        "},
    );
}

#[test]
fn append_items_to_list() {
    assert_update(
        indoc! {"
            # List

            - a
            - b
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $list: {}
                content: \"- c\"
        "},
        indoc! {"
            # List

            - a
            - b
            - c
        "},
    );
}

#[test]
fn expect_range_allows_bulk_delete() {
    assert_update(
        indoc! {"
            # Doc

            drop

            drop
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $paragraph: { $text: drop }
                expect: { max: 20 }
        "},
        indoc! {"
            # Doc
        "},
    );
}

#[test]
fn append_under_header() {
    assert_update(
        indoc! {"
            # Status

            existing
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Status
                content: Reviewed.
        "},
        indoc! {"
            # Status

            existing

            Reviewed.
        "},
    );
}

#[test]
fn insert_after_list_item() {
    assert_update(
        indoc! {"
            # List

            - a
            - b
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $item: a
                content: \"- x\"
        "},
        indoc! {"
            # List

            - a
            - x
            - b
        "},
    );
}

#[test]
fn set_and_block_op_combine() {
    assert_update(
        indoc! {"
            ---
            status: active
            ---
            # Status

            old
        "},
        indoc! {"
            filter: {}
            update:
              $set: { reviewed: true }
              $replaceText: { $paragraph: old, from: old, to: new }
        "},
        indoc! {"
            ---
            status: active
            reviewed: true
            ---

            # Status

            new
        "},
    );
}

#[test]
fn expect_violation_reports_selection() {
    let err = update_err(
        indoc! {"
            # Doc

            drop

            drop
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $paragraph: { $text: drop }
                expect: 1
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $delete expects 1 block, selected 2
              1 › \"drop\"
              1 › \"drop\"
            hint: narrow with $within or $matches, or raise expect"}
    );
}

#[test]
fn overlap_is_rejected() {
    let err = update_err(
        indoc! {"
            # Section

            para
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $section: Section
              $replaceText:
                $paragraph: para
                from: para
                to: gone
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            overlapping selections: $delete and $replaceText both touch
              1 › \"Section\"
            hint: block operator extents must be disjoint"}
    );
}

#[test]
fn append_on_paragraph_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            para
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $paragraph: para
                content: child
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $append target is not a container (header, item, list, quote, or footnote)
              1 › \"para\""}
    );
}

#[test]
fn replace_text_missing_anchor_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            para
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $paragraph: para
                from: absent
                to: x
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replaceText 'from' must occur exactly once in the selected block
              1 › \"para\""}
    );
}

#[test]
fn unknown_payload_key_is_parse_error() {
    assert_str_eq!(
        parse_err(indoc! {"
            filter: {}
            update:
              $delete: { content: x }
        "}),
        "unknown key 'content' in '$delete'"
    );
}

#[test]
fn missing_payload_is_parse_error() {
    assert_str_eq!(
        parse_err(indoc! {"
            filter: {}
            update:
              $replace:
                $paragraph: x
        "}),
        "'$replace' requires the 'content' key"
    );
}

#[test]
fn block_op_in_find_is_rejected() {
    assert_str_eq!(
        parse_operation(
            indoc! {"
                filter: {}
                update:
                  $delete: {}
            "},
            OperationKind::Find,
        )
        .expect_err("find rejects update")
        .to_string(),
        "'find' does not support the 'update' field"
    );
}

#[test]
fn delete_header_node_dissolves_into_enclosing_section() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration

            ### Q3 Milestones

            Deliver block operations spec
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $header: Goals
                expect: 1
        "},
        indoc! {"
            # Roadmap

            Ship the editor integration

            ## Q3 Milestones

            Deliver block operations spec
        "},
    );
}

#[test]
fn replace_header_node_with_heading_retitles() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration

            ### Q3 Milestones

            Deliver block operations spec
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $header: Goals
                content: \"## Aims\"
                expect: 1
        "},
        indoc! {"
            # Roadmap

            ## Aims

            Ship the editor integration

            ### Q3 Milestones

            Deliver block operations spec
        "},
    );
}

#[test]
fn replace_header_node_with_non_heading_dissolves_around() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration

            ### Q3 Milestones

            Deliver block operations spec
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $header: Goals
                content: A short summary line.
                expect: 1
        "},
        indoc! {"
            # Roadmap

            A short summary line.

            Ship the editor integration

            ## Q3 Milestones

            Deliver block operations spec
        "},
    );
}

#[test]
fn delete_section_still_removes_the_whole_tree() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration

            ### Q3 Milestones

            Deliver block operations spec
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $section: Goals
                expect: 1
        "},
        indoc! {"
            # Roadmap
        "},
    );
}

#[test]
fn insert_after_header_node_lands_at_top_of_section() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $header: Goals
                content: A framing sentence.
        "},
        indoc! {"
            # Roadmap

            ## Goals

            A framing sentence.

            Ship the editor integration
        "},
    );
}

#[test]
fn insert_after_section_lands_below_the_whole_tree() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration

            ## Later
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $section: Goals
                content: \"## Inserted\"
        "},
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration

            ## Inserted

            ## Later
        "},
    );
}

#[test]
fn insert_after_empty_section_lands_as_sibling() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            ## Later

            Later content
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $section: Goals
                content: \"## Inserted\"
        "},
        indoc! {"
            # Roadmap

            ## Goals

            ## Inserted

            ## Later

            Later content
        "},
    );
}

#[test]
fn insert_after_empty_section_inside_or_lands_as_sibling() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            ## Later

            Later content
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $or:
                  - $section: Goals
                content: \"## Inserted\"
        "},
        indoc! {"
            # Roadmap

            ## Goals

            ## Inserted

            ## Later

            Later content
        "},
    );
}

#[test]
fn delete_header_node_beside_replace_text_inside_is_legal() {
    assert_update(
        indoc! {"
            # Roadmap

            ## Goals

            Ship the editor integration
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $header: Goals
              $replaceText:
                $within: Goals
                $paragraph: {}
                from: Ship
                to: Deliver
        "},
        indoc! {"
            # Roadmap

            Deliver the editor integration
        "},
    );
}

#[test]
fn delete_all_headers_dissolves_each() {
    assert_update(
        indoc! {"
            # Doc

            ## Chapter

            body one

            ### Part

            body two
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $header: {}
                expect: 3
        "},
        indoc! {"
            body one

            body two
        "},
    );
}

#[test]
fn document_expect_passes_when_matched_count_matches() {
    assert_update(
        indoc! {"
            # Doc

            drop
        "},
        indoc! {"
            filter: {}
            expect: 1
            update:
              $delete:
                $paragraph: drop
        "},
        indoc! {"
            # Doc
        "},
    );
}

#[test]
fn document_expect_violation_aborts_and_lists_documents() {
    let err = update_err(
        indoc! {"
            # Alpha

            keep
            _
            # Beta

            keep
        "},
        indoc! {"
            filter: {}
            expect: 1
            update:
              $set: { reviewed: true }
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            update expects 1 document, matched 2
              1 › Alpha
              2 › Beta
            hint: adjust the filter or raise expect"}
    );
}

#[test]
fn document_expect_counts_are_independent_of_block_expect() {
    let err = update_err(
        indoc! {"
            # Doc

            drop

            drop
        "},
        indoc! {"
            filter: {}
            expect: 2
            update:
              $delete:
                $paragraph: { $text: drop }
                expect: 2
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            update expects 2 documents, matched 1
              1 › Doc
            hint: adjust the filter or raise expect"}
    );
}

#[test]
fn document_expect_in_find_is_parse_error() {
    assert_str_eq!(
        parse_operation(
            indoc! {"
                filter: {}
                expect: 1
            "},
            OperationKind::Find,
        )
        .expect_err("find rejects expect")
        .to_string(),
        "'find' does not support the 'expect' field"
    );
}

#[test]
fn document_expect_in_count_is_parse_error() {
    assert_str_eq!(
        parse_operation(
            indoc! {"
                filter: {}
                expect: 1
            "},
            OperationKind::Count,
        )
        .expect_err("count rejects expect")
        .to_string(),
        "'count' does not support the 'expect' field"
    );
}

#[test]
fn delete_section_after_unselected_sibling_is_one_target() {
    assert_update(
        indoc! {"
            # Doc

            first paragraph

            ## Section

            section body

            ## Other

            other body
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $section: Section
                expect: 1
        "},
        indoc! {"
            # Doc

            first paragraph

            ## Other

            other body
        "},
    );
}

#[test]
fn insert_after_section_after_unselected_sibling_lands_once() {
    assert_update(
        indoc! {"
            # Doc

            first paragraph

            ## Section

            section body

            ## Other

            other body
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $section: Section
                content: \"## Inserted\\n\\nadded\"
        "},
        indoc! {"
            # Doc

            first paragraph

            ## Section

            section body

            ## Inserted

            added

            ## Other

            other body
        "},
    );
}

#[test]
fn delete_every_item_removes_the_list() {
    assert_update(
        indoc! {"
            # Doc

            - one
            - two

            after
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $item: {}
        "},
        indoc! {"
            # Doc

            after
        "},
    );
}

#[test]
fn replace_every_header_keeps_each_section() {
    assert_update(
        indoc! {"
            # A

            ## B

            ## C
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $header: {}
                content: \"## X\"
        "},
        indoc! {"
            # X

            ## X

            ## X
        "},
    );
}

#[test]
fn insert_after_header_whose_subsections_all_match_goes_below_the_header() {
    assert_update(
        indoc! {"
            # A

            ## B

            ## C
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $header: {}
                content: new
        "},
        indoc! {"
            # A

            new

            ## B

            new

            ## C

            new
        "},
    );
}

#[test]
fn insert_after_keeps_ordered_list_start_number() {
    assert_update(
        indoc! {"
            # Doc

            anchor
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $paragraph: anchor
                content: |
                  3. one
                  4. two
        "},
        indoc! {"
            # Doc

            anchor

            3. one
            4. two
        "},
    );
}

#[test]
fn insert_after_parses_djot_content() {
    assert_update_with(
        DjotOptions::default().into(),
        indoc! {"
            # Doc

            anchor
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $paragraph: anchor
                content: \"*strong* and _emph_\"
        "},
        indoc! {"
            # Doc

            anchor

            *strong* and _emph_
        "},
    );
}

#[test]
fn replace_text_parses_djot_content() {
    assert_update_with(
        DjotOptions::default().into(),
        indoc! {"
            # Doc

            old
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $paragraph: old
                to: \"*strong* text\"
        "},
        indoc! {"
            # Doc

            *strong* text
        "},
    );
}

#[test]
fn block_op_matching_nothing_leaves_document_unchanged() {
    assert_eq!(
        update_changes(
            indoc! {"
                # Doc

                ```python
                code
                ```
            "},
            indoc! {"
                filter: {}
                update:
                  $delete:
                    $header: missing
                    expect: 0
            "},
        ),
        (1, vec![]),
    );
}

#[test]
fn block_op_matching_a_block_changes_document() {
    assert_eq!(
        update_changes(
            indoc! {"
                # Doc

                keep

                drop
            "},
            indoc! {"
                filter: {}
                update:
                  $delete:
                    $paragraph: { $text: drop }
            "},
        ),
        (1, vec![("1".to_string(), "# Doc\n\nkeep\n".to_string())]),
    );
}

#[test]
fn insert_after_header_places_fragment_section_one_level_below() {
    assert_update(
        indoc! {"
            # Parent

            text
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $header: Parent
                content: \"## Child\"
        "},
        indoc! {"
            # Parent

            ## Child

            text
        "},
    );
}

#[test]
fn insert_after_header_takes_level_of_existing_sub_section() {
    assert_update(
        indoc! {"
            # Parent

            ### Existing
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $header: Parent
                content: \"# Child\"
        "},
        indoc! {"
            # Parent

            ### Child

            ### Existing
        "},
    );
}

#[test]
fn insert_before_section_in_document_starting_at_second_level() {
    assert_update(
        indoc! {"
            ## First

            text

            ## Second

            text
        "},
        indoc! {"
            filter: {}
            update:
              $insertBefore:
                $section: Second
                content: \"# Inserted\"
        "},
        indoc! {"
            ## First

            text

            ## Inserted

            ## Second

            text
        "},
    );
}

#[test]
fn insert_after_section_in_document_starting_at_second_level() {
    assert_update(
        indoc! {"
            ## First

            text
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $section: First
                content: \"### Inserted\"
        "},
        indoc! {"
            ## First

            text

            ## Inserted
        "},
    );
}

#[test]
fn append_fragment_keeps_relative_levels_inside_it() {
    assert_update(
        indoc! {"
            # Parent

            text
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Parent
                content: \"## First\\n\\n#### Second\"
        "},
        indoc! {"
            # Parent

            text

            ## First

            #### Second
        "},
    );
}

#[test]
fn append_fragment_past_level_six_is_written_at_level_six() {
    assert_update(
        indoc! {"
            ##### Parent

            text
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Parent
                content: \"# First\\n\\n## Second\"
        "},
        indoc! {"
            ##### Parent

            text

            ###### First

            ###### Second
        "},
    );
}

#[test]
fn replace_text_keeps_header_level() {
    assert_update(
        indoc! {"
            # Doc

            ### Old

            text
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $header: Old
                to: New
        "},
        indoc! {"
            # Doc

            ### New

            text
        "},
    );
}

#[test]
fn replace_header_with_heading_keeps_header_level() {
    assert_update(
        indoc! {"
            # Doc

            ### Old

            text
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $header: Old
                content: \"# New\"
        "},
        indoc! {"
            # Doc

            ### New

            text
        "},
    );
}

#[test]
fn replace_header_with_non_heading_takes_level_of_replaced_header() {
    assert_update(
        indoc! {"
            # Doc

            ### Old

            text
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $header: Old
                content: \"summary\\n\\n# New\"
        "},
        indoc! {"
            # Doc

            summary

            ### New

            text
        "},
    );
}

#[test]
fn delete_header_with_skipped_level_keeps_contents_at_its_level() {
    assert_update(
        indoc! {"
            # Doc

            ### First

            text

            #### Inner

            text

            ### Last
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $header: First
        "},
        indoc! {"
            # Doc

            text

            ### Inner

            text

            ### Last
        "},
    );
}

#[test]
fn replace_header_with_paragraph_keeps_contents_at_its_level() {
    assert_update(
        indoc! {"
            # Doc

            ### First

            text

            #### Inner

            text

            ### Last
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $header: First
                content: summary
        "},
        indoc! {"
            # Doc

            summary

            text

            ### Inner

            text

            ### Last
        "},
    );
}

#[test]
fn fragment_top_headings_at_different_levels_land_at_one_level() {
    assert_update(
        indoc! {"
            # Doc

            text
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Doc
                content: \"### First\\n\\n## Second\\n\\n#### Inner\\n\\n# Third\"
        "},
        indoc! {"
            # Doc

            text

            ## First

            ## Second

            #### Inner

            ## Third
        "},
    );
}

fn footnote_doc() -> &'static str {
    indoc! {"
        # Doc

        First text.[^n]

        [^n]: note
    "}
}

#[test]
fn replace_text_keeps_footnote_reference() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: First
                from: First
                to: Second
        "},
        indoc! {"
            # Doc

            Second text.[^n]

            [^n]: note
        "},
    );
}

#[test]
fn replace_keeps_footnote_reference() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $replace:
                $text: First
                content: \"Other text.[^n]\"
        "},
        indoc! {"
            # Doc

            Other text.[^n]

            [^n]: note
        "},
    );
}

#[test]
fn append_keeps_footnote_reference() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Doc
                content: \"More text.[^n]\"
        "},
        indoc! {"
            # Doc

            First text.[^n]

            [^n]: note

            More text.[^n]
        "},
    );
}

#[test]
fn insert_before_keeps_footnote_reference() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $insertBefore:
                $text: First
                content: \"Earlier text.[^n]\"
        "},
        indoc! {"
            # Doc

            Earlier text.[^n]

            First text.[^n]

            [^n]: note
        "},
    );
}

#[test]
fn footnote_reference_matches_label_in_other_case() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $text: First
                content: \"Later text.[^N]\"
        "},
        indoc! {"
            # Doc

            First text.[^n]

            Later text.[^N]

            [^n]: note
        "},
    );
}

#[test]
fn escaped_footnote_reference_in_payload_stays_literal() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $text: First
                content: 'Later text.\\[^n]'
        "},
        indoc! {"
            # Doc

            First text.[^n]

            Later text.\\[^n]

            [^n]: note
        "},
    );
}

#[test]
fn undefined_footnote_label_in_payload_stays_text() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $text: First
                content: \"Later text.[^x]\"
        "},
        indoc! {"
            # Doc

            First text.[^n]

            Later text.[^x]

            [^n]: note
        "},
    );
}

#[test]
fn payload_with_own_footnote_definition_keeps_it() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Doc
                content: \"More text.[^m][^n]\\n\\n[^m]: other note\"
        "},
        indoc! {"
            # Doc

            First text.[^n]

            [^n]: note

            More text.[^m][^n]

            [^m]: other note
        "},
    );
}

#[test]
fn payload_with_unclosed_code_fence_stays_code() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Doc
                content: \"```\\ncode [^n]\"
        "},
        indoc! {"
            # Doc

            First text.[^n]

            [^n]: note

            ```
            code [^n]
            ```
        "},
    );
}

#[test]
fn replace_text_keeps_literal_footnote_marker_literal() {
    assert_update(
        indoc! {"
            # Doc

            First \\[^n] text.[^n]

            [^n]: note
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: First
                from: First
                to: Second
        "},
        indoc! {"
            # Doc

            Second \\[^n] text.[^n]

            [^n]: note
        "},
    );
}

#[test]
fn replace_text_keeps_literal_footnote_marker_in_header_literal() {
    assert_update(
        indoc! {"
            # First \\[^n] title

            Text.[^n]

            [^n]: note
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $header: { $text: First }
                from: First
                to: Second
        "},
        indoc! {"
            # Second \\[^n] title

            Text.[^n]

            [^n]: note
        "},
    );
}

fn replace_alpha_with_beta() -> &'static str {
    indoc! {"
        filter: {}
        update:
          $replaceText:
            $text: alpha
            from: alpha
            to: beta
    "}
}

#[test]
fn replace_text_keeps_djot_syntax() {
    assert_update_with(
        DjotOptions::default().into(),
        indoc! {"
            # Doc

            alpha _emph_ and *strong* and {=mark=}
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            beta _emph_ and *strong* and {=mark=}
        "},
    );
}

#[test]
fn replace_text_keeps_inline_comment() {
    assert_update(
        indoc! {"
            # Doc

            Some <!-- note --> alpha
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            Some <!-- note --> beta
        "},
    );
}

#[test]
fn replace_text_keeps_escaped_hash_at_paragraph_start() {
    assert_update(
        indoc! {"
            # Doc

            \\# alpha
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            \\# beta
        "},
    );
}

#[test]
fn replace_text_keeps_escaped_dash_at_paragraph_start() {
    assert_update(
        indoc! {"
            # Doc

            \\- alpha *strong*
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            \\- beta *strong*
        "},
    );
}

#[test]
fn replace_text_keeps_escaped_ordered_marker_at_paragraph_start() {
    assert_update(
        indoc! {"
            # Doc

            1\\. alpha *strong*
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            1\\. beta *strong*
        "},
    );
}

#[test]
fn replace_text_keeps_escaped_quote_marker_at_paragraph_start() {
    assert_update(
        indoc! {"
            # Doc

            \\> alpha *strong*
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            \\> beta *strong*
        "},
    );
}

#[test]
fn replace_text_edits_list_item() {
    assert_update(
        indoc! {"
            # Doc

            - first
            - alpha *strong*
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            - first
            - beta *strong*
        "},
    );
}

#[test]
fn replace_text_edits_task_item() {
    assert_update(
        indoc! {"
            # Doc

            - [x] alpha *strong*
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            - [x] beta *strong*
        "},
    );
}

#[test]
fn replace_text_into_several_blocks_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            alpha text
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: alpha
                from: alpha
                to: \"one\\n\\ntwo\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replaceText result must stay a single block of the same kind
              1 › \"alpha text\"
            hint: use $replace to change the block, $insertAfter to add blocks, or $delete to remove it"}
    );
}

#[test]
fn replace_text_turning_paragraph_into_heading_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            alpha text
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: alpha
                from: alpha
                to: \"# alpha\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replaceText result must stay a single block of the same kind
              1 › \"alpha text\"
            hint: use $replace to change the block, $insertAfter to add blocks, or $delete to remove it"}
    );
}

#[test]
fn text_selector_matches_djot_syntax() {
    assert_update_with(
        DjotOptions::default().into(),
        indoc! {"
            # Doc

            first _emph_

            second *strong*
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $text: \"_emph_\"
        "},
        indoc! {"
            # Doc

            second *strong*
        "},
    );
}

#[test]
fn append_with_taken_footnote_label_is_rejected() {
    let err = update_err(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Doc
                content: \"More text.[^n]\\n\\n[^n]: other note\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $append content defines [^n] already defined in the document or by this update
              1 › \"Doc\"
            hint: use another label, or $replace the existing definition"}
    );
}

#[test]
fn insert_after_with_taken_footnote_label_in_other_case_is_rejected() {
    let err = update_err(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $text: First
                content: \"More text.[^N]\\n\\n[^N]: other note\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $insertAfter content defines [^N] already defined in the document or by this update
              1 › \"First text.[^n]\"
            hint: use another label, or $replace the existing definition"}
    );
}

#[test]
fn replace_footnote_definition_with_same_label_is_allowed() {
    assert_update(
        footnote_doc(),
        indoc! {"
            filter: {}
            update:
              $replace:
                $footnote: {}
                content: \"[^n]: new note\"
        "},
        indoc! {"
            # Doc

            First text.[^n]

            [^n]: new note
        "},
    );
}

#[test]
fn append_with_frontmatter_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            Text.
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Doc
                content: \"---\\nstatus: draft\\n---\\n\\nMore text.\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $append content cannot carry frontmatter
              1 › \"Doc\"
            hint: change frontmatter fields with $set"}
    );
}

#[test]
fn replace_with_frontmatter_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            Text.
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $paragraph: Text.
                content: \"---\\nstatus: draft\\n---\\n\\nOther text.\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replace content cannot carry frontmatter
              1 › \"Text.\"
            hint: change frontmatter fields with $set"}
    );
}

#[test]
fn replace_text_without_from_keeps_inline_comment() {
    assert_update(
        indoc! {"
            # Doc

            Some <!-- note --> alpha
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: alpha
                to: beta
        "},
        indoc! {"
            # Doc

            beta <!-- note -->
        "},
    );
}

#[test]
fn replace_text_from_ignores_comment_text() {
    assert_update(
        indoc! {"
            # Doc

            Some <!-- alpha --> alpha
        "},
        replace_alpha_with_beta(),
        indoc! {"
            # Doc

            Some <!-- alpha --> beta
        "},
    );
}

#[test]
fn replace_text_from_found_only_in_comment_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            Some <!-- alpha --> text
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: Some
                from: alpha
                to: beta
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replaceText 'from' must occur exactly once in the selected block
              1 › \"Some text\""}
    );
}

#[test]
fn replace_text_from_spanning_comment_keeps_it() {
    assert_update(
        indoc! {"
            # Doc

            Some <!-- note --> alpha text
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: alpha
                from: Some alpha
                to: Other
        "},
        indoc! {"
            # Doc

            Other <!-- note --> text
        "},
    );
}

#[test]
fn replace_text_emptying_block_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            alpha
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: alpha
                from: alpha
                to: \"\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replaceText result must stay a single block of the same kind
              1 › \"alpha\"
            hint: use $replace to change the block, $insertAfter to add blocks, or $delete to remove it"}
    );
}

#[test]
fn replace_text_adding_checkbox_to_item_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            - alpha
        "},
        indoc! {"
            filter: {}
            update:
              $replaceText:
                $text: alpha
                to: \"[x] done\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $replaceText result must stay a single block of the same kind
              1 › \"alpha\"
            hint: use $replace to change the block, $insertAfter to add blocks, or $delete to remove it"}
    );
}

#[test]
fn insert_after_defining_same_footnote_at_two_targets_is_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            First text.

            Second text.
        "},
        indoc! {"
            filter: {}
            update:
              $insertAfter:
                $text: text
                content: \"More text.[^m]\\n\\n[^m]: other note\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $insertAfter content defines [^m] already defined in the document or by this update
              1 › \"Second text.\"
            hint: use another label, or $replace the existing definition"}
    );
}

#[test]
fn two_operators_defining_same_footnote_are_rejected() {
    let err = update_err(
        indoc! {"
            # Doc

            First text.

            Second text.
        "},
        indoc! {"
            filter: {}
            update:
              $replace:
                $text: First
                content: \"Other text.[^m]\\n\\n[^m]: one note\"
              $insertAfter:
                $text: Second
                content: \"More text.[^m]\\n\\n[^m]: another note\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $insertAfter content defines [^m] already defined in the document or by this update
              1 › \"Second text.\"
            hint: use another label, or $replace the existing definition"}
    );
}

#[test]
fn payload_error_names_only_the_first_operator_blocks() {
    let err = update_err(
        indoc! {"
            # Doc

            First text.

            Second text.
        "},
        indoc! {"
            filter: {}
            update:
              $append:
                $header: Doc
                content: \"---\\nstatus: draft\\n---\\n\\nMore text.\"
              $replace:
                $text: Second
                content: \"---\\nstatus: draft\\n---\\n\\nOther text.\"
        "},
    );
    assert_str_eq!(
        err,
        indoc! {"
            $append content cannot carry frontmatter
              1 › \"Doc\"
            hint: change frontmatter fields with $set"}
    );
}

#[test]
fn text_selector_matches_djot_table_syntax() {
    assert_update_with(
        DjotOptions::default().into(),
        indoc! {"
            # Doc

            | a | b |
            |---|---|
            | _emph_ | x |

            Text.
        "},
        indoc! {"
            filter: {}
            update:
              $delete:
                $table: { $text: \"_emph_\" }
        "},
        indoc! {"
            # Doc

            Text.
        "},
    );
}
