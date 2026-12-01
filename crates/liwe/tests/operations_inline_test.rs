use indoc::indoc;
use pretty_assertions::assert_eq;

use liwe::graph::{Graph, GraphContext};
use liwe::model::config::InlineType;
use liwe::model::Key;
use liwe::operations::{inline, references, InlineConfig};

#[test]
fn inline_self_reference_as_section_is_rejected() {
    assert_eq!(
        "Invalid target: Document cannot be inlined into itself",
        inline_self_reference(InlineType::Section)
    );
}

#[test]
fn inline_self_reference_as_quote_is_rejected() {
    assert_eq!(
        "Invalid target: Document cannot be inlined into itself",
        inline_self_reference(InlineType::Quote)
    );
}

fn inline_self_reference(inline_type: InlineType) -> String {
    let mut graph = Graph::new();
    graph.insert_document(
        Key::name("index"),
        indoc! {"
            # Index

            ## Section

            [Index](index)
        "}
        .to_string(),
    );

    let key = Key::name("index");
    let tree = (&graph).collect(&key);
    let ref_id = references(&tree, graph.key_index())[0].id;

    let config = InlineConfig {
        inline_type,
        keep_target: false,
    };

    match inline(&graph, &key, ref_id, &config) {
        Ok(_) => "ok".to_string(),
        Err(error) => error.to_string(),
    }
}

#[test]
fn inline_removes_other_links_to_the_deleted_target_in_the_source() {
    let mut graph = Graph::new();
    graph.insert_document(
        Key::name("index"),
        indoc! {"
            # Index

            ## Section

            [Note](note)

            See [the note](note) for details.

            [Note](note)
        "}
        .to_string(),
    );
    graph.insert_document(Key::name("note"), "# Note\n\nnote text\n".to_string());

    let key = Key::name("index");
    let tree = (&graph).collect(&key);
    let ref_id = references(&tree, graph.key_index())[0].id;
    let config = InlineConfig {
        inline_type: InlineType::Section,
        keep_target: false,
    };

    let changes = inline(&graph, &key, ref_id, &config).unwrap();

    assert_eq!(
        vec![(
            Key::name("index"),
            indoc! {"
                # Index

                ## Section

                See the note for details.

                ### Note

                note text
            "}
            .to_string()
        )],
        changes.updates
    );
    assert_eq!(vec![Key::name("note")], changes.removes);
}

fn inline_note(index: &str, note: &str) -> Vec<(Key, String)> {
    let mut graph = Graph::new();
    graph.insert_document(Key::name("index"), index.to_string());
    graph.insert_document(Key::name("note"), note.to_string());

    let key = Key::name("index");
    let tree = (&graph).collect(&key);
    let ref_id = references(&tree, graph.key_index())[0].id;
    let config = InlineConfig {
        inline_type: InlineType::Section,
        keep_target: false,
    };

    inline(&graph, &key, ref_id, &config).unwrap().updates
}

#[test]
fn inline_renames_colliding_footnotes() {
    assert_eq!(
        vec![(
            Key::name("index"),
            indoc! {"
                # Index

                Text.[^n]

                [^n]: index note

                ## Note

                Note text.[^N-2] More.[^m]

                [^N-2]: first note

                [^m]: second note
            "}
            .to_string()
        )],
        inline_note(
            indoc! {"
                # Index

                Text.[^n]

                [Note](note)

                [^n]: index note
            "},
            indoc! {"
                # Note

                Note text.[^N] More.[^m]

                [^N]: first note

                [^m]: second note
            "},
        )
    );
}

#[test]
fn inline_keeps_footnotes_without_collisions() {
    assert_eq!(
        vec![(
            Key::name("index"),
            indoc! {"
                # Index

                Text.[^first]

                [^first]: index note

                ## Note

                Note text.[^second]

                [^second]: note note
            "}
            .to_string()
        )],
        inline_note(
            indoc! {"
                # Index

                Text.[^first]

                [Note](note)

                [^first]: index note
            "},
            indoc! {"
                # Note

                Note text.[^second]

                [^second]: note note
            "},
        )
    );
}
