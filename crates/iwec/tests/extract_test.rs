use crate::fixture::Fixture;
use diwe::config::{ActionDefinition, Configuration, Extract, LinkType, Sort};
use serde_json::json;

#[tokio::test]
async fn extract_list_sections() {
    let f = Fixture::with_documents(vec![(
        "1",
        "# Root\n\n## Section A\n\nContent A\n\n## Section B\n\nContent B\n",
    )])
    .await;

    let result = f
        .call_tool("iwe_extract", json!({"key": "1", "list": true}))
        .await;
    let output = Fixture::result_json(&result);

    let sections = output.as_array().unwrap();
    assert_eq!(sections.len(), 3);
    assert_eq!(sections[0]["title"], "Root");
    assert_eq!(sections[1]["title"], "Section A");
    assert_eq!(sections[2]["title"], "Section B");
}

#[tokio::test]
async fn extract_by_section_title() {
    let f = Fixture::with_documents(vec![(
        "1",
        "# Root\n\n## Section A\n\nContent A\n\n## Section B\n\nContent B\n",
    )])
    .await;

    let result = f
        .call_tool("iwe_extract", json!({"key": "1", "section": "Section A"}))
        .await;
    let output = Fixture::result_json(&result);

    assert!(!output["creates"].as_array().unwrap().is_empty());
    assert!(!output["updates"].as_array().unwrap().is_empty());

    let created_key = output["creates"][0]["key"].as_str().unwrap();
    let retrieve = f
        .call_tool(
            "iwe_retrieve",
            json!({"keys": [created_key], "depth": 0, "backlinks": false}),
        )
        .await;
    let docs = Fixture::result_json(&retrieve);
    let content = docs[0]["content"].as_str().unwrap();
    assert!(content.contains("Content A"));
}

#[tokio::test]
async fn extract_by_block_number() {
    let f = Fixture::with_documents(vec![(
        "1",
        "# Root\n\n## Section A\n\nContent A\n\n## Section B\n\nContent B\n",
    )])
    .await;

    let result = f
        .call_tool("iwe_extract", json!({"key": "1", "block": 3}))
        .await;
    let output = Fixture::result_json(&result);

    let created_content = output["creates"][0]["content"].as_str().unwrap();
    assert!(created_content.contains("Content B"));
}

#[tokio::test]
async fn extract_dry_run() {
    let f = Fixture::with_documents(vec![("1", "# Root\n\n## Sub\n\nText\n")]).await;

    let result = f
        .call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Sub", "dry_run": true}),
        )
        .await;
    let output = Fixture::result_json(&result);
    assert!(!output["creates"].as_array().unwrap().is_empty());

    let find = f.call_tool("iwe_find", json!({})).await;
    assert_eq!(Fixture::result_json(&find).as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn extract_not_found() {
    let f = Fixture::with_documents(vec![]).await;

    let result = f
        .try_call_tool("iwe_extract", json!({"key": "nonexistent", "block": 1}))
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn extract_carries_referenced_footnote_definition() {
    let f = Fixture::with_documents(vec![(
        "1",
        "# Root\n\n## Section A\n\nContent A.[^a]\n\n## Section B\n\nContent B.\n\n[^a]: note a\n",
    )])
    .await;

    let result = f
        .call_tool("iwe_extract", json!({"key": "1", "section": "Section A"}))
        .await;
    let output = Fixture::result_json(&result);
    let created_key = output["creates"][0]["key"].as_str().unwrap().to_string();

    assert_eq!(
        "# Section A\n\nContent A.[^a]\n\n[^a]: note a\n",
        retrieved_content(&f, &created_key).await
    );
    assert_eq!(
        format!(
            "# Root\n\n[Section A]({})\n\n## Section B\n\nContent B.\n",
            created_key
        ),
        retrieved_content(&f, "1").await
    );
}

#[tokio::test]
async fn extract_top_level_heading_by_block_number() {
    let f = Fixture::with_documents(vec![(
        "1",
        "# First\n\nContent A\n\n# Second\n\nContent B\n",
    )])
    .await;

    let result = f
        .call_tool(
            "iwe_extract",
            json!({"key": "1", "block": 2, "new_key": "second"}),
        )
        .await;
    Fixture::result_json(&result);

    assert_eq!(
        "# Second\n\nContent B\n",
        retrieved_content(&f, "second").await
    );
    assert_eq!(
        "[Second](second)\n\n# First\n\nContent A\n",
        retrieved_content(&f, "1").await
    );
}

fn config_with_extract_action() -> Configuration {
    let mut config = Configuration::default();
    config.actions.insert(
        "extract_wiki".to_string(),
        ActionDefinition::Extract(Extract {
            title: "Extract".to_string(),
            link_type: Some(LinkType::WikiLink),
            key_template: "parts/{{slug}}".to_string(),
        }),
    );
    config.actions.insert(
        "sort".to_string(),
        ActionDefinition::Sort(Sort {
            title: "Sort".to_string(),
            reverse: Some(false),
        }),
    );
    config
}

#[tokio::test]
async fn extract_to_new_key() {
    let f = Fixture::with_documents(vec![(
        "1",
        "# Root\n\n## Section A\n\nContent A\n\n## Section B\n\nContent B\n",
    )])
    .await;

    let result = f
        .call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Section A", "new_key": "notes/part-a"}),
        )
        .await;
    let output = Fixture::result_json(&result);

    assert_eq!(output["creates"][0]["key"], "notes/part-a");
    assert_eq!(
        "# Section A\n\nContent A\n",
        retrieved_content(&f, "notes/part-a").await
    );
    assert_eq!(
        "# Root\n\n[Section A](notes/part-a)\n\n## Section B\n\nContent B\n",
        retrieved_content(&f, "1").await
    );
}

#[tokio::test]
async fn extract_to_existing_new_key_fails() {
    let f = Fixture::with_documents(vec![
        ("1", "# Root\n\n## Section A\n\nContent A\n"),
        ("2", "# Other\n"),
    ])
    .await;

    let error = f
        .try_call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Section A", "new_key": "2"}),
        )
        .await
        .unwrap_err();

    assert_eq!(Fixture::error_message(error), "Document '2' already exists");
    assert_eq!(
        "# Root\n\n## Section A\n\nContent A\n",
        retrieved_content(&f, "1").await
    );
}

#[tokio::test]
async fn extract_to_new_key_outside_workspace_fails() {
    let f = Fixture::with_documents(vec![("1", "# Root\n\n## Section A\n\nContent A\n")]).await;

    let error = f
        .try_call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Section A", "new_key": "../outside"}),
        )
        .await
        .unwrap_err();

    assert_eq!(
        Fixture::error_message(error),
        "Key '../outside' must stay inside the workspace: no leading '/' and no '..' segments"
    );
}

#[tokio::test]
async fn extract_with_configured_action() {
    let f = Fixture::with_documents_and_config(
        vec![("1", "# Root\n\n## Section A\n\nContent A\n")],
        config_with_extract_action(),
    )
    .await;

    let result = f
        .call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Section A", "action": "extract_wiki"}),
        )
        .await;
    let output = Fixture::result_json(&result);

    assert_eq!(output["creates"][0]["key"], "parts/section-a");
    assert_eq!(
        "# Root\n\n[[parts/section-a]]\n",
        retrieved_content(&f, "1").await
    );
}

#[tokio::test]
async fn extract_with_action_and_new_key_uses_action_link_type() {
    let f = Fixture::with_documents_and_config(
        vec![("1", "# Root\n\n## Section A\n\nContent A\n")],
        config_with_extract_action(),
    )
    .await;

    let result = f
        .call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Section A", "action": "extract_wiki", "new_key": "part-a"}),
        )
        .await;
    let output = Fixture::result_json(&result);

    assert_eq!(output["creates"][0]["key"], "part-a");
    assert_eq!("# Root\n\n[[part-a]]\n", retrieved_content(&f, "1").await);
}

#[tokio::test]
async fn extract_with_unknown_action_fails() {
    let f = Fixture::with_documents_and_config(
        vec![("1", "# Root\n\n## Section A\n\nContent A\n")],
        config_with_extract_action(),
    )
    .await;

    let error = f
        .try_call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Section A", "action": "missing"}),
        )
        .await
        .unwrap_err();

    assert_eq!(Fixture::error_message(error), "Action 'missing' not found");
}

#[tokio::test]
async fn extract_with_non_extract_action_fails() {
    let f = Fixture::with_documents_and_config(
        vec![("1", "# Root\n\n## Section A\n\nContent A\n")],
        config_with_extract_action(),
    )
    .await;

    let error = f
        .try_call_tool(
            "iwe_extract",
            json!({"key": "1", "section": "Section A", "action": "sort"}),
        )
        .await
        .unwrap_err();

    assert_eq!(
        Fixture::error_message(error),
        "Action 'sort' is not an extract action"
    );
}

async fn retrieved_content(f: &Fixture, key: &str) -> String {
    let retrieve = f
        .call_tool(
            "iwe_retrieve",
            json!({"keys": [key], "depth": 0, "backlinks": false}),
        )
        .await;
    Fixture::result_json(&retrieve)[0]["content"]
        .as_str()
        .unwrap()
        .to_string()
}
