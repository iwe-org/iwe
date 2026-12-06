use std::sync::Once;

use indoc::indoc;
use liwe::graph::{Graph, GraphContext};
use liwe::model::config::MarkdownOptions;

#[test]
fn squash_text() {
    squash(
        indoc! {"
            [](2)
            _
            text
            "},
        indoc! {"
            text
            "},
    );
}

#[test]
fn squash_invalid_ref_text() {
    squash(
        indoc! {"
            [](2)
            "},
        indoc! {"
            [](2)
            "},
    );
}

#[test]
fn squash_after_text() {
    squash(
        indoc! {"
            text 1

            [](2)

            _
            text 2
            "},
        indoc! {"
            text 1

            text 2
            "},
    );
}

#[test]
fn squash_before_text() {
    squash(
        indoc! {"
            [](2)

            text 1
            _
            text 2
            "},
        indoc! {"
            text 2

            text 1
            "},
    );
}

#[test]
fn squash_no_text() {
    squash(
        indoc! {"
            # file 1 title

            [file 2 title](2)

            _
            # file 2 title
            "},
        indoc! {"
            # file 1 title

            ## file 2 title
            "},
    );
}

#[test]
fn squash_single_child_with_text() {
    squash(
        indoc! {"
            # file 1 title

            [file 2 title](2)

            _
            # file 2 title

            text 2
            "},
        indoc! {"
            # file 1 title

            ## file 2 title

            text 2
            "},
    );
}

#[test]
fn squash_single_next_with_text() {
    squash(
        indoc! {"
            # file 1 title

            text

            [file 2 title](2)

            _
            # file 2 title

            text
            "},
        indoc! {"
            # file 1 title

            text

            ## file 2 title

            text
            "},
    );
}

#[test]
fn squash_two_refs() {
    squash(
        indoc! {"
            [](2)

            [](3)
            _
            # title 1
            _
            # title 2
            "},
        indoc! {"
            # title 1

            # title 2
            "},
    );
}

#[test]
fn squash_depth_counter() {
    squash(
        indoc! {"
            # title 1

            [title 2](2)

            text

            [title 2](2)

            _
            # title 2

            [title 3](3)

            _
            # title 3
            "},
        indoc! {"
            # title 1

            text

            ## title 2

            ### title 3

            ## title 2

            ### title 3
            "},
    );
}

#[test]
fn squash_keeps_reference_before_later_subsections() {
    squash(
        indoc! {"
            # A

            para 1

            [B](2)

            para 2

            ## Sub

            sub text
            _
            # B

            b text
            "},
        indoc! {"
            # A

            para 1

            para 2

            ## B

            b text

            ## Sub

            sub text
            "},
    );
}

#[test]
fn squash_caps_heading_levels_at_six() {
    setup();
    let state: liwe::model::State = (1..=8)
        .map(|n| {
            let content = if n < 8 {
                format!("# D{}\n\n[D{}]({})\n", n, n + 1, n + 1)
            } else {
                format!("# D{}\n\nend\n", n)
            };
            (n.to_string(), content)
        })
        .collect();
    let graph = &Graph::import(&state, MarkdownOptions::default(), None);
    let mut patch = Graph::new();
    let document_tree = graph.squash(&"1".into(), 10);
    patch.build_key_from_iter(&"1".into(), document_tree.iter());
    assert_eq!(
        patch.export_key(&"1".into()).unwrap(),
        indoc! {"
            # D1

            ## D2

            ### D3

            #### D4

            ##### D5

            ###### D6

            ###### D7

            ###### D8

            end
        "}
    );
}

#[test]
fn squash_three_refs() {
    squash(
        indoc! {"
            [](2)

            [](3)

            [](4)
            _
            # title 1
            _
            # title 2
            _
            # title 3
            "},
        indoc! {"
            # title 1

            # title 2

            # title 3
            "},
    );
}

#[test]
fn squash_two_levels() {
    squash(
        indoc! {"
            # file 1 title

            [file 2 title](2)

            _
            # file 2 title

            text 2

            [file 3 title](3)
            _
            # file 3 title
            "},
        indoc! {"
            # file 1 title

            ## file 2 title

            text 2

            ### file 3 title
            "},
    );
}

#[test]
fn squash_infinite_recursion() {
    squash(
        indoc! {"
            # file 1 title

            text 1

            [file 2 title](2)

            _
            # file 2 title

            text 2

            [file 1 title](1)
            "},
        indoc! {"
            # file 1 title

            text 1

            ## file 2 title

            text 2

            [file 1 title](1)
            "},
    );
}

#[test]
fn squash_cycle_with_many_references_stops_at_visited_documents() {
    setup();
    let state: liwe::model::State = [
        (
            "1".to_string(),
            "# One\n\n[Two](2)\n\n[Two](2)\n".to_string(),
        ),
        (
            "2".to_string(),
            "# Two\n\n[One](1)\n\n[One](1)\n".to_string(),
        ),
    ]
    .into_iter()
    .collect();
    let graph = &Graph::import(&state, MarkdownOptions::default(), None);
    let mut patch = Graph::new();
    let document_tree = graph.squash(&"1".into(), 60);
    patch.build_key_from_iter(&"1".into(), document_tree.iter());
    assert_eq!(
        patch.export_key(&"1".into()).unwrap(),
        indoc! {"
            # One

            ## Two

            [One](1)

            [One](1)

            ## Two

            [One](1)

            [One](1)
        "}
    );
}

#[test]
fn squash_preserves_root_frontmatter() {
    setup();
    let state: liwe::model::State = [
        (
            "1".to_string(),
            "---\ntitle: Kept\n---\n\n# One\n\n[](2)".to_string(),
        ),
        ("2".to_string(), "text".to_string()),
    ]
    .into_iter()
    .collect();
    let graph = &Graph::import(&state, MarkdownOptions::default(), None);
    let mut patch = Graph::new();
    let document_tree = graph.squash(&"1".into(), 2);
    patch.build_key_from_iter(&"1".into(), document_tree.iter());
    assert_eq!(
        patch.export_key(&"1".into()).unwrap(),
        indoc! {"
            ---
            title: Kept
            ---

            # One

            text
        "}
    );
}

#[test]
fn squash_renames_colliding_footnotes_in_inclusion_order() {
    squash(
        indoc! {"
            Root.[^n]

            [Second](2)

            [Third](3)

            [^n]: root note
            _
            Second.[^n]

            [^n]: second note
            _
            Third.[^n]

            [^n]: third note
            "},
        indoc! {"
            Root.[^n]

            Second.[^n-2]

            [^n-2]: second note

            Third.[^n-3]

            [^n-3]: third note

            [^n]: root note
            "},
    );
}

#[test]
fn squash_renames_nested_footnotes_in_their_own_pass() {
    squash(
        indoc! {"
            Root.[^n]

            [Second](2)

            [^n]: root note
            _
            Second.[^n] Other.[^m]

            [Third](3)

            [^n]: second note

            [^m]: other note
            _
            Third.[^n] Other.[^m]

            [^n]: third note

            [^m]: third other note
            "},
        indoc! {"
            Root.[^n]

            Second.[^n-2] Other.[^m]

            Third.[^n-3] Other.[^m-2]

            [^n-3]: third note

            [^m-2]: third other note

            [^n-2]: second note

            [^m]: other note

            [^n]: root note
            "},
    );
}

#[test]
fn squash_does_not_expand_link_inside_footnote() {
    squash(
        indoc! {"
            Root.[^n]

            [^n]: [Second](2)
            _
            Second text
            "},
        indoc! {"
            Root.[^n]

            [^n]: [Second](2)
            "},
    );
}

#[test]
fn squash_inside_section_places_sections_one_level_below() {
    squash(
        indoc! {"
            # header-1

            [](2)
            _
            ## header-2

            #### header-3
            "},
        indoc! {"
            # header-1

            ## header-2

            #### header-3
            "},
    );
}

#[test]
fn squash_at_top_level_takes_level_of_neighbour_section() {
    squash(
        indoc! {"
            [](2)

            ## header-1
            _
            # header-2

            ### header-3
            "},
        indoc! {"
            ## header-2

            #### header-3

            ## header-1
            "},
    );
}

#[test]
fn squash_at_top_level_without_sections_places_sections_at_first_level() {
    squash(
        indoc! {"
            text

            [](2)
            _
            ## header-2

            ### header-3
            "},
        indoc! {"
            text

            # header-2

            ## header-3
            "},
    );
}

fn squash(source: &str, expected: &str) {
    setup();

    let graph = &Graph::import(
        &source
            .split("\n_\n")
            .enumerate()
            .map(|(index, text)| (format!("{}", index + 1), text.trim().to_string()))
            .collect(),
        MarkdownOptions::default(),
        None,
    );
    let mut patch = Graph::new();
    let document_tree = graph.squash(&"1".into(), 2);
    patch.build_key_from_iter(&"1".into(), document_tree.iter());

    assert_eq!(expected, patch.export_key(&"1".into()).unwrap());
}

static INIT: Once = Once::new();

fn setup() {
    INIT.call_once(|| {
        let _ = env_logger::builder().try_init();
    });
}
