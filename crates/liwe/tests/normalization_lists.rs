use std::sync::Once;

use indoc::indoc;
use liwe::markdown::MarkdownReader;
use pretty_assertions::assert_str_eq;

use liwe::graph::Graph;

#[test]
fn normalization_adjacent_lists_stay_separate() {
    let expected = indoc! {"
        - a

        * b

        - c

        1. d

        1) e
        "};
    compare(
        expected,
        indoc! {"
        - a

        + b

        * c

        1. d

        1) e
        "},
    );
    compare(expected, expected);
}

#[test]
fn normalization_list_item() {
    compare(
        indoc! {"
        - item 1
        "},
        indoc! {"
        - item 1
        "},
    );
}

#[test]
fn normalization_list_item_with_quote() {
    compare(
        indoc! {"
        - > item 1
        - > item 2
        "},
        indoc! {"
        - > item 1
        - > item 2
        "},
    );
}

#[test]
fn normalization_list_item_with_line() {
    compare(
        indoc! {"
        ------------------------------------------------------------------------

        - --- test
        "},
        indoc! {"
        - ---
        - --- test
        "},
    );
}

#[test]
fn normalization_dual_dash_list_item() {
    normalize(indoc! {"
        - - item 1
        "});
}

#[test]
fn normalization_dual_dash_list_item2() {
    normalize(indoc! {"
        - - item 1
        - item 2
        "});
}

#[test]
fn normalization_dual_dash_two_items_list_item() {
    normalize(indoc! {"
        - - item 1
          - item 2
        "});
}

#[test]
fn normalization_dual_dash_three_items_list_item() {
    normalize(indoc! {"
        - - - item 1
          - item 2
        "});
}

#[test]
fn normalization_dual_dash_two_items_ordered_list_item() {
    compare(
        indoc! {"
        1. 1. item 1
           2. item 2
        "},
        indoc! {"
        1.  1.  item 1
            2.  item 2
        "},
    );
}

#[test]
fn normalization_item_starting_with_ordered_list_keeps_start() {
    normalize(indoc! {"
        - 7. item 1
        - 9. item 2
        "});
}

#[test]
fn normalization_ordered_item_starting_with_bullet_list() {
    normalize(indoc! {"
        1. - item 1
        2. - item 2
        "});
}

#[test]
fn normalization_item_starting_with_quote_keeps_inline_formatting() {
    normalize(indoc! {"
        - > text with **strong**, *emphasis* and [link](https://example.com)
        "});
}

#[test]
fn normalization_item_starting_with_quote_followed_by_text() {
    normalize(indoc! {"
        - > quote

          text
        "});
}

#[test]
fn normalization_item_starting_with_table_keeps_formatting_and_alignment() {
    normalize(indoc! {"
        - | **a** | [b](https://example.com) |   c |
          |:------|:------------------------:|----:|
          | 1     |            2             |   3 |
        "});
}

#[test]
fn normalization_item_starting_with_header() {
    normalize(indoc! {"
        - # header
        - ## header 2
        "});
}

#[test]
fn normalization_item_starting_with_code_block() {
    normalize(indoc! {"
        - ```
          code
          ```

          text
        "});
}

fn normalize(text: &str) {
    compare(text, text);
}

#[test]
fn normalization_list_items_with_text() {
    compare(
        indoc! {"
        - item 1

          text

          text
        "},
        indoc! {"
        - item 1

          text

          text
        "},
    );
}

#[test]
fn normalization_numbered_list_item() {
    compare(
        indoc! {"
        1. item 1
        "},
        indoc! {"
        1.  item 1
        "},
    );
}

#[test]
fn normalization_numbered_list_2_items() {
    compare(
        indoc! {"
        1. item 1
        2. item 1
        "},
        indoc! {"
        1.  item 1
        1.  item 1
        "},
    );
}

#[test]
fn normalization_numbered_list_in_list() {
    compare(
        indoc! {"
        1. item 1
           1. item 1
        "},
        indoc! {"
        1.  item 1
            1.  item 1
        "},
    );
}

#[test]
fn normalization_numbered_list_with_para() {
    compare(
        indoc! {"
        1. item 1

           para
        "},
        indoc! {"
        1.  item 1

            para
        "},
    );
}

#[test]
fn normalization_list_after_para() {
    compare(
        indoc! {"
        - item

        text

        - item-2
        "},
        indoc! {"
        - item

        text

        - item-2
        "},
    );
}

#[test]
fn normalization_two_list_items() {
    compare(
        indoc! {"
        - item 1
        - item 2
        "},
        indoc! {"
        - item 1
        - item 2
        "},
    );
}

#[test]
fn normalization_sub_list_item() {
    compare(
        indoc! {"
        - item 1
          - sub item 1
        "},
        indoc! {"
        - item 1
          - sub item 1
        "},
    );
}

#[test]
fn normalization_two_sub_list_item() {
    compare(
        indoc! {"
        - item 1
          - sub item 1
          - sub item 2
        "},
        indoc! {"
        - item 1
          - sub item 1
          - sub item 2
        "},
    );
}

#[test]
fn normalization_three_sub_lists_item() {
    compare(
        indoc! {"
        - item 1
          - sub item 1
            - sub item 2
        "},
        indoc! {"
        - item 1
          - sub item 1
            - sub item 2
        "},
    );
}

#[test]
fn normalization_two_list_with_sub_items() {
    compare(
        indoc! {"
        - item 1
          - sub item 1
        - item 2
          - sub item 2
        "},
        indoc! {"
        - item 1
          - sub item 1
        - item 2
          - sub item 2
        "},
    );
}

#[test]
fn normalization_ordered_list() {
    compare(
        indoc! {"
        1. list item
        "},
        indoc! {"
        1. list item
        "},
    );
}

#[test]
fn normalization_ordered_list_with_sub_list() {
    compare(
        indoc! {"
        1. list item
           - sub list item
        "},
        indoc! {"
        1. list item
           - sub list item
        "},
    );
}

#[test]
fn normalization_ordered_list_and_bullet_list() {
    compare(
        indoc! {"
        - sub list item

        1. list item
        "},
        indoc! {"
        - sub list item

        1. list item
        "},
    );
}

#[test]
fn checkmark_list() {
    compare(
        indoc! {"
        - [x] list item
        - [ ] list item
        "},
        indoc! {"
        - [x] list item
        - [ ] list item
        "},
    );
}

#[test]
fn normalization_table_in_a_list_item() {
    compare(
        indoc! {"
        - list item

          | a   | b   |
          | --- | --- |
          | 1   | 2   |
        "},
        indoc! {"
        - list item
          | a | b |
          |---|---|
          | 1 | 2 |
        "},
    );
}

#[test]
fn normalization_quote_in_a_list_item() {
    compare(
        indoc! {"
        - list item

          > quoted text
        "},
        indoc! {"
        - list item
          > quoted text
        "},
    );
}

#[test]
fn normalization_bullet_items_ending_with_code_block_are_separated() {
    compare(
        indoc! {"
        - item 1

          ```text
          some config
          ```

        - item 2

          ```text
          some config
          ```
        "},
        indoc! {"
        - item 1

          ```text
          some config
          ```

        - item 2

          ```text
          some config
          ```
        "},
    );
}

#[test]
fn normalization_bullet_items_ending_with_code_block_get_blank_line_added() {
    compare(
        indoc! {"
        - item 1

          ```text
          some config
          ```

        - item 2

          ```text
          some config
          ```
        "},
        indoc! {"
        - item 1

          ```text
          some config
          ```
        - item 2

          ```text
          some config
          ```
        "},
    );
}

#[test]
fn normalization_ordered_items_ending_with_code_block_are_separated() {
    compare(
        indoc! {"
        1. item 1

           ```text
           some config
           ```

        2. item 2

           ```text
           some config
           ```
        "},
        indoc! {"
        1. item 1

           ```text
           some config
           ```
        2. item 2

           ```text
           some config
           ```
        "},
    );
}

#[test]
fn normalization_bullet_items_ending_with_table_are_separated() {
    compare(
        indoc! {"
        - item 1

          | a   | b   |
          | --- | --- |
          | 1   | 2   |

        - item 2

          | a   | b   |
          | --- | --- |
          | 1   | 2   |
        "},
        indoc! {"
        - item 1

          | a | b |
          |---|---|
          | 1 | 2 |
        - item 2

          | a | b |
          |---|---|
          | 1 | 2 |
        "},
    );
}

#[test]
fn normalization_ordered_item_text_after_code_block_is_kept() {
    compare(
        indoc! {"
        1. item

           ```bash
           code
           ```

           text after code
        "},
        indoc! {"
        1. item
           ```bash
           code
           ```
           text after code
        "},
    );
}

#[test]
fn normalization_bullet_item_text_after_code_blocks_is_kept() {
    compare(
        indoc! {"
        - item

          ```
          code 1
          ```

          text 1

          ```
          code 2
          ```

          text 2
        "},
        indoc! {"
        - item
          ```
          code 1
          ```
          text 1
          ```
          code 2
          ```
          text 2
        "},
    );
}

#[test]
fn normalization_bullet_item_text_after_rule_is_kept() {
    compare(
        indoc! {"
        - item

          ------------------------------------------------------------------------

          text after rule
        "},
        indoc! {"
        - item
          ***
          text after rule
        "},
    );
}

#[test]
fn normalization_bullet_item_text_after_header_is_separate() {
    compare(
        indoc! {"
        - item

          ## header

          text after header
        "},
        indoc! {"
        - item
          ## header
          text after header
        "},
    );
}

#[test]
fn normalization_item_keeps_blank_line_before_ordered_list_not_starting_at_one() {
    let expected = indoc! {"
        - item

          3. first
          4. second
        "};
    compare(expected, expected);
}

#[test]
fn normalization_item_with_ordered_list_not_starting_at_one_keeps_other_items_separated() {
    let expected = indoc! {"
        - item

          3. first
          4. second

        - other
        "};
    compare(
        expected,
        indoc! {"
        - item

          3. first
          4. second
        - other
        "},
    );
    compare(expected, expected);
}

#[test]
fn normalization_item_ordered_list_starting_at_one_stays_tight() {
    let expected = indoc! {"
        - item
          1. first
          2. second
        "};
    compare(expected, expected);
}

fn compare(expected: &str, denormalized: &str) {
    setup();

    let mut graph = Graph::new();

    graph.from_markdown("key".into(), denormalized, MarkdownReader::new());

    let normalized = graph.to_markdown(&"key".into());

    assert_str_eq!(expected, normalized);
}

static INIT: Once = Once::new();

fn setup() {
    INIT.call_once(|| {
        let _ = env_logger::builder().try_init();
    });
}
