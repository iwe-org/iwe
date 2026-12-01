use crate::fixture::Fixture;
use diwe::config::{Configuration, MarkdownOptions, WikiLinkPath};
use serde_json::json;

#[tokio::test]
async fn squash_expands_references() {
    let f = Fixture::with_documents(vec![
        ("1", "# Parent\n\n[Child](2)\n"),
        ("2", "# Child\n\nChild content here\n"),
    ])
    .await;

    let result = f
        .call_tool("iwe_squash", json!({"key": "1", "depth": 2}))
        .await;
    let text = Fixture::result_text(&result);

    assert!(text.contains("Parent"));
    assert!(text.contains("Child content here"));
}

#[tokio::test]
async fn squash_single_document() {
    let f = Fixture::with_documents(vec![("1", "# Solo\n\nJust text\n")]).await;

    let result = f.call_tool("iwe_squash", json!({"key": "1"})).await;
    let text = Fixture::result_text(&result);

    assert!(text.contains("Solo"));
    assert!(text.contains("Just text"));
}

#[tokio::test]
async fn squash_not_found() {
    let f = Fixture::with_documents(vec![("1", "# Doc\n")]).await;

    let result = f
        .try_call_tool("iwe_squash", json!({"key": "nonexistent"}))
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn squash_writes_resolved_wiki_link_in_full_mode() {
    let f = Fixture::with_documents_and_config(
        vec![
            ("main", "# Main\n\ntext [[target]]\n"),
            ("sub/target", "# Target\n"),
        ],
        Configuration {
            markdown: MarkdownOptions {
                wiki_link_path: WikiLinkPath::Full,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;

    let result = f.call_tool("iwe_squash", json!({"key": "main"})).await;

    assert_eq!(
        "# Main\n\ntext [[sub/target]]\n",
        Fixture::result_text(&result)
    );
}

#[tokio::test]
async fn squash_renames_colliding_footnote_label() {
    let f = Fixture::with_documents(vec![
        (
            "1",
            "# Parent\n\nParent text.[^n]\n\n[Child](2)\n\n[^n]: parent note\n",
        ),
        ("2", "# Child\n\nChild text.[^n]\n\n[^n]: child note\n"),
    ])
    .await;

    let result = f
        .call_tool("iwe_squash", json!({"key": "1", "depth": 2}))
        .await;

    assert_eq!(
        "# Parent\n\nParent text.[^n]\n\n[^n]: parent note\n\n## Child\n\nChild text.[^n-2]\n\n[^n-2]: child note\n",
        Fixture::result_text(&result)
    );
}
