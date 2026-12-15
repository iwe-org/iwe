use pretty_assertions::assert_eq;

use liwe::graph::Graph;
use liwe::model::Key;
use liwe::operations::rename;

fn graph_with(documents: &[(&str, &str)]) -> Graph {
    let mut graph = Graph::new();
    for (key, content) in documents {
        graph.insert_document(Key::name(key), content.to_string());
    }
    graph
}

#[test]
fn rename_to_key_differing_only_in_case_from_another_document_is_rejected() {
    let graph = graph_with(&[("source", "# Source\n"), ("other", "# Other\n")]);

    let error = rename(&graph, &Key::name("source"), &Key::name("Other")).unwrap_err();

    assert_eq!("Document 'other' already exists", error.to_string());
}

#[test]
fn rename_changing_only_the_case_of_the_same_document_is_allowed() {
    let graph = graph_with(&[("source", "# Source\n")]);

    let changes = rename(&graph, &Key::name("source"), &Key::name("Source")).unwrap();

    assert_eq!(
        vec![(Key::name("Source"), "# Source\n".to_string())],
        changes.creates
    );
    assert_eq!(vec![Key::name("source")], changes.removes);
}

#[test]
fn rename_updates_link_in_quote_starting_a_list_item() {
    let graph = graph_with(&[
        ("source", "# Source\n"),
        ("other", "- > see [Source](source)\n- > **text**\n"),
    ]);

    let changes = rename(&graph, &Key::name("source"), &Key::name("target")).unwrap();

    assert_eq!(
        vec![(
            Key::name("other"),
            "- > see [Source](target)\n- > **text**\n".to_string()
        )],
        changes.updates
    );
}

#[test]
fn rename_to_key_with_hidden_or_empty_segment_is_rejected() {
    let graph = graph_with(&[("source", "# Source\n")]);

    let errors: Vec<String> = [".", "dir/", ".hidden", "dir/.note", "a//b"]
        .iter()
        .map(|key| {
            rename(&graph, &Key::name("source"), &Key::name(key))
                .unwrap_err()
                .to_string()
        })
        .collect();

    assert_eq!(
        vec!["Invalid target: Key segments cannot be empty or start with '.'"; 5],
        errors
    );
}
