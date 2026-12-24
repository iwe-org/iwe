use crate::fixture::Fixture;
use diwe::config::{ActionDefinition, Attach, Configuration};
use rmcp::model::ResourceContents;

#[tokio::test]
async fn list_resources_includes_documents() {
    let f = Fixture::with_documents(vec![("1", "# Doc one\n"), ("2", "# Doc two\n")]).await;

    let result = f.list_resources().await;
    assert!(result.resources.len() >= 5);

    let uris: Vec<&str> = result.resources.iter().map(|r| r.uri.as_str()).collect();
    assert!(uris.contains(&"iwe://tree"));
    assert!(uris.contains(&"iwe://stats"));
    assert!(uris.contains(&"iwe://documents/1"));
    assert!(uris.contains(&"iwe://documents/2"));
}

#[tokio::test]
async fn read_document_resource() {
    let f = Fixture::with_documents(vec![("1", "# Hello\n\nWorld\n")]).await;

    let result = f.read_resource("iwe://documents/1").await;
    let text = match &result.contents[0] {
        ResourceContents::TextResourceContents { text, .. } => text.clone(),
        _ => panic!("expected text resource"),
    };
    assert!(text.contains("Hello"));
    assert!(text.contains("World"));
}

#[tokio::test]
async fn read_tree_resource() {
    let f =
        Fixture::with_documents(vec![("1", "# Root\n\n[Child](2)\n"), ("2", "# Child\n")]).await;

    let result = f.read_resource("iwe://tree").await;
    let text = match &result.contents[0] {
        ResourceContents::TextResourceContents { text, .. } => text.clone(),
        _ => panic!("expected text resource"),
    };
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(json.as_array().unwrap().len() >= 1);
}

#[tokio::test]
async fn read_tree_resource_includes_documents_without_heading() {
    let f = Fixture::with_documents(vec![
        ("1", "# Root\n\n[Child](2)\n"),
        ("2", "# Child\n"),
        ("3", "Text\n"),
    ])
    .await;

    let result = f.read_resource("iwe://tree").await;
    let text = match &result.contents[0] {
        ResourceContents::TextResourceContents { text, .. } => text.clone(),
        _ => panic!("expected text resource"),
    };
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let keys: Vec<&str> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, vec!["1", "3"]);
}

#[tokio::test]
async fn read_stats_resource() {
    let f = Fixture::with_documents(vec![("1", "# Doc\n")]).await;

    let result = f.read_resource("iwe://stats").await;
    let text = match &result.contents[0] {
        ResourceContents::TextResourceContents { text, .. } => text.clone(),
        _ => panic!("expected text resource"),
    };
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["totalDocuments"], 1);
}

#[tokio::test]
async fn list_resources_includes_config() {
    let f = Fixture::with_documents(vec![("1", "# Doc\n")]).await;

    let result = f.list_resources().await;
    let uris: Vec<&str> = result.resources.iter().map(|r| r.uri.as_str()).collect();
    assert!(uris.contains(&"iwe://config"));
}

#[tokio::test]
async fn read_config_resource() {
    let mut config = Configuration::default();
    config.actions.insert(
        "today".to_string(),
        ActionDefinition::Attach(Attach {
            title: "Add Date".to_string(),
            key_template: "daily".to_string(),
            document_template: "# Daily\n\n{{content}}\n".to_string(),
        }),
    );

    let f = Fixture::with_documents_and_config(vec![("1", "# Doc\n")], config).await;

    let result = f.read_resource("iwe://config").await;
    let text = match &result.contents[0] {
        ResourceContents::TextResourceContents { text, .. } => text.clone(),
        _ => panic!("expected text resource"),
    };
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(json["markdown"].is_object());
    assert!(json["workspace"].is_object());
    assert_eq!(json["library"], json["workspace"]);
    assert!(json["actions"].is_array());

    let actions = json["actions"].as_array().unwrap();
    let attach_action = actions.iter().find(|a| a["name"] == "today").unwrap();
    assert_eq!(attach_action["action_type"], "attach");
    assert_eq!(attach_action["title"], "Add Date");
    assert_eq!(attach_action["target_key"], "daily");
}

#[tokio::test]
async fn read_config_resource_with_malformed_key_template_errors_without_panic() {
    let mut config = Configuration::default();
    config.actions.insert(
        "broken".to_string(),
        ActionDefinition::Attach(Attach {
            title: "Broken".to_string(),
            key_template: "daily/{{ today".to_string(),
            document_template: "# Daily\n\n{{content}}\n".to_string(),
        }),
    );

    let f = Fixture::with_documents_and_config(vec![("1", "# Doc\n")], config).await;

    assert!(f.try_read_resource("iwe://config").await.is_err());

    let stats = f.read_resource("iwe://stats").await;
    assert!(matches!(
        &stats.contents[0],
        ResourceContents::TextResourceContents { .. }
    ));
}

#[tokio::test]
async fn read_config_resource_lists_actions_sorted_by_name() {
    let mut config = Configuration::default();
    for name in ["gamma", "alpha", "beta"] {
        config.actions.insert(
            name.to_string(),
            ActionDefinition::Attach(Attach {
                title: name.to_uppercase(),
                key_template: format!("{name}-target"),
                document_template: "{{content}}".to_string(),
            }),
        );
    }

    let f = Fixture::with_documents_and_config(vec![("1", "# Doc\n")], config).await;

    let result = f.read_resource("iwe://config").await;
    let text = match &result.contents[0] {
        ResourceContents::TextResourceContents { text, .. } => text.clone(),
        _ => panic!("expected text resource"),
    };
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        json["actions"],
        serde_json::json!([
            {"name": "alpha", "action_type": "attach", "title": "ALPHA", "target_key": "alpha-target"},
            {"name": "beta", "action_type": "attach", "title": "BETA", "target_key": "beta-target"},
            {"name": "gamma", "action_type": "attach", "title": "GAMMA", "target_key": "gamma-target"},
        ])
    );
}
