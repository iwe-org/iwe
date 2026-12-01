use std::sync::Once;

use indoc::indoc;
use liwe::markdown::MarkdownReader;
use pretty_assertions::assert_str_eq;

use liwe::graph::Graph;

#[test]
fn normalization_code_block() {
    compare(
        indoc! {"
        ```rust

        fn main() {
            println!(\"Hello, world!\");
        }
        ```
        "},
        indoc! {"
        ```rust

        fn main() {
            println!(\"Hello, world!\");
        }
        ```
        "},
    );
}

#[test]
fn code_block_info_string_is_written_right_after_the_fence() {
    compare(
        indoc! {"
        ```lang
        code
        ```

        ```lang
        code
        ```
        "},
        indoc! {"
        ``` lang
        code
        ```

        ~~~~   lang
        code
        ~~~~
        "},
    );
}

#[test]
fn normalization_raw_inline() {
    compare(
        indoc! {"
        `<buffer>`{=html}
        "},
        indoc! {"
        `<buffer>`{=html}
        "},
    );
}

#[test]
fn normalization_just_code() {
    compare(
        indoc! {"
        ```test
        code
        ```
        "},
        indoc! {"
        ```test
        code
        ```
        "},
    );
}

#[test]
fn normalization_inline_code() {
    compare(
        indoc! {"
        some `inline code` here
        "},
        indoc! {"
        some `inline code` here
        "},
    );
}

#[test]
fn raw_keeps_blank_lines() {
    setup();
    compare(
        indoc! {"
        para

        ```

        raw block

        ```
    "},
        indoc! {"
        para

        ```

        raw block

        ```
    "},
    );
}

#[test]
fn raw_keeps_blank_lines_and_spaces() {
    setup();
    compare(
        indoc! {"
        para

        ```

         raw block

        ```
    "},
        indoc! {"
        para

        ```

         raw block

        ```
    "},
    );
}

#[test]
fn raw_in_a_list_item() {
    setup();
    compare(
        indoc! {"
        - list item

          ```markdown
          raw block line 1

          raw block line 2
          ```
    "},
        indoc! {"
        - list item

          ```markdown
          raw block line 1

          raw block line 2
          ```
    "},
    );
}

#[test]
fn raw_in_a_list_item_without_blank_line() {
    setup();
    compare(
        indoc! {"
        - list item

          ```markdown
          raw block line
          ```
    "},
        indoc! {"
        - list item
          ```markdown
          raw block line
          ```
    "},
    );
}

#[test]
fn raw_in_an_ordered_list_item() {
    setup();
    compare(
        indoc! {"
        1. list item

           ```markdown
           raw block line
           ```
    "},
        indoc! {"
        1. list item
           ```markdown
           raw block line
           ```
    "},
    );
}

#[test]
fn raw_as_only_block_in_a_list_item() {
    setup();
    compare(
        indoc! {"
        - ```markdown
          raw block line
          ```
    "},
        indoc! {"
        - ```markdown
          raw block line
          ```
    "},
    );
}

#[test]
fn code_block_with_nested_fence_uses_longer_token() {
    setup();
    compare(
        indoc! {"
        ````
        ```
        nested code
        ```
        ````
        "},
        indoc! {"
        ````
        ```
        nested code
        ```
        ````
        "},
    );
}

#[test]
fn code_block_keeps_leading_and_trailing_blank_lines() {
    setup();
    compare(
        indoc! {"
        ```rust

        let value = 1;

        ```
        "},
        indoc! {"
        ```rust

        let value = 1;

        ```
        "},
    );
}

#[test]
fn code_block_keeps_only_blank_lines() {
    setup();
    compare(
        indoc! {"
        ```


        ```
        "},
        indoc! {"
        ```


        ```
        "},
    );
}

#[test]
fn empty_code_block_stays_empty() {
    setup();
    compare(
        indoc! {"
        ```
        ```
        "},
        indoc! {"
        ```
        ```
        "},
    );
}

#[test]
fn code_block_in_list_item_keeps_blank_lines() {
    setup();
    compare(
        indoc! {"
        - item

          ```

          code
          ```
        "},
        indoc! {"
        - item

          ```

          code
          ```
        "},
    );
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
