use chrono::Local;
use diwe::config::{ActionDefinition, Attach, Configuration, MarkdownOptions, WorkspaceOptions};
use indoc::indoc;
use std::fs::{create_dir_all, read_to_string, write};
use std::process::Command;
use tempfile::TempDir;

#[test]
fn attach_to_subdir_target_writes_relative_url() {
    let temp_dir = setup_workspace(
        vec![("foo/bar", "today", "# Title\n\n{{content}}\n")],
        vec![("baz/qux", "# Qux\n")],
        vec![("foo/bar", "# Bar\n")],
    );
    let temp_path = temp_dir.path();

    let output = run_attach(temp_path, &["--to", "today", "-k", "baz/qux"]);
    assert!(
        output.status.success(),
        "attach should succeed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let target = read_to_string(temp_path.join("foo/bar.md")).unwrap();
    assert_eq!(
        target,
        indoc! {"
            # Bar

            [Qux](../baz/qux)
        "}
    );
}

#[test]
fn attach_to_same_dir_target_writes_bare_url() {
    let temp_dir = setup_workspace(
        vec![("foo/bar", "today", "# Title\n\n{{content}}\n")],
        vec![("foo/qux", "# Qux\n")],
        vec![("foo/bar", "# Bar\n")],
    );
    let temp_path = temp_dir.path();

    let output = run_attach(temp_path, &["--to", "today", "-k", "foo/qux"]);
    assert!(
        output.status.success(),
        "attach should succeed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let target = read_to_string(temp_path.join("foo/bar.md")).unwrap();
    assert_eq!(
        target,
        indoc! {"
            # Bar

            [Qux](qux)
        "}
    );
}

#[test]
fn attach_creates_subdir_target_with_relative_url() {
    let temp_dir = setup_workspace(
        vec![("foo/bar", "today", "# Title\n\n{{content}}\n")],
        vec![("baz/qux", "# Qux\n")],
        vec![],
    );
    let temp_path = temp_dir.path();

    let output = run_attach(temp_path, &["--to", "today", "-k", "baz/qux"]);
    assert!(
        output.status.success(),
        "attach should succeed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let target = read_to_string(temp_path.join("foo/bar.md")).unwrap();
    assert_eq!(
        target,
        indoc! {"
            # Title

            [Qux](../baz/qux)
        "}
    );
}

#[test]
fn attach_honors_refs_extension() {
    let temp_dir = setup_workspace_with_extension(
        ".md",
        vec![("foo/bar", "today", "# Title\n\n{{content}}\n")],
        vec![("baz/qux", "# Qux\n")],
        vec![("foo/bar", "# Bar\n")],
    );
    let temp_path = temp_dir.path();

    let output = run_attach(temp_path, &["--to", "today", "-k", "baz/qux"]);
    assert!(
        output.status.success(),
        "attach should succeed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let target = read_to_string(temp_path.join("foo/bar.md")).unwrap();
    assert_eq!(
        target,
        indoc! {"
            # Bar

            [Qux](../baz/qux.md)
        "}
    );
}

#[test]
fn attach_list_with_malformed_key_template_exits_without_panic() {
    let temp_dir = setup_workspace(
        vec![("daily/{{ today", "broken", "# Title\n\n{{content}}\n")],
        vec![],
        vec![],
    );

    let output = run_attach(temp_dir.path(), &["--list"]);

    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn attach_with_malformed_key_template_exits_without_panic() {
    let temp_dir = setup_workspace(
        vec![("daily/{{ today", "broken", "# Title\n\n{{content}}\n")],
        vec![("note", "# Note\n")],
        vec![],
    );

    let output = run_attach(temp_dir.path(), &["--to", "broken", "-k", "note"]);

    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn attach_with_malformed_document_template_exits_without_panic() {
    let temp_dir = setup_workspace(
        vec![("new-target", "broken", "# Title\n\n{{ content")],
        vec![("note", "# Note\n")],
        vec![],
    );

    let output = run_attach(temp_dir.path(), &["--to", "broken", "-k", "note"]);

    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn attach_refuses_to_overwrite_an_unindexed_target() {
    let temp_dir = setup_workspace(
        vec![("target", "pin", "# Target\n\n{{content}}\n")],
        vec![("source", "# Source\n")],
        vec![("target", "# Existing\n\nKept content\n")],
    );
    let temp_path = temp_dir.path();
    write(temp_path.join(".gitignore"), "target.md\n").expect("Should write ignore file");

    let output = run_attach(temp_path, &["--to", "pin", "-k", "source"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "Error: 'target' exists but is not indexed; refusing to overwrite it\n"
    );
    assert_eq!(
        read_to_string(temp_path.join("target.md")).unwrap(),
        "# Existing\n\nKept content\n"
    );
}

#[test]
fn attach_key_template_uses_workspace_date_format() {
    let config = Configuration {
        workspace: WorkspaceOptions {
            date_format: Some("%Y/%m".to_string()),
            ..Default::default()
        },
        ..Default::default()
    };
    let temp_dir = setup_workspace_with_config(
        config,
        vec![("{{today}}", "monthly", "# Title\n\n{{content}}\n")],
        vec![("source", "# Source\n")],
        vec![],
    );
    let temp_path = temp_dir.path();
    let expected_key = Local::now().format("%Y/%m").to_string();

    let list = run_attach(temp_path, &["--list"]);
    assert_eq!(
        String::from_utf8_lossy(&list.stdout),
        format!("monthly\tTitle\t{}\n", expected_key)
    );

    let output = run_attach(temp_path, &["--to", "monthly", "-k", "source"]);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("Attached 'source' to '{}' as [Source]\n", expected_key)
    );
    assert_eq!(
        read_to_string(temp_path.join(format!("{}.md", expected_key))).unwrap(),
        "# Title\n\n[Source](../source)\n"
    );
}

#[test]
fn attach_now_uses_time_format() {
    let config = Configuration {
        workspace: WorkspaceOptions {
            date_format: Some("%m".to_string()),
            time_format: Some("%Y".to_string()),
            ..Default::default()
        },
        markdown: MarkdownOptions {
            date_format: Some("%m".to_string()),
            time_format: Some("%Y".to_string()),
            ..Default::default()
        },
        ..Default::default()
    };
    let temp_dir = setup_workspace_with_config(
        config,
        vec![(
            "log-{{now}}-{{today}}",
            "log",
            "# {{now}} {{today}}\n\n{{content}}\n",
        )],
        vec![("source", "# Source\n")],
        vec![],
    );
    let temp_path = temp_dir.path();
    let now = Local::now();
    let year = now.format("%Y").to_string();
    let month = now.format("%m").to_string();

    let output = run_attach(temp_path, &["--to", "log", "-k", "source"]);
    assert!(
        output.status.success(),
        "attach should succeed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        read_to_string(temp_path.join(format!("log-{}-{}.md", year, month))).unwrap(),
        format!("# {} {}\n\n[Source](source)\n", year, month)
    );
}

fn setup_workspace(
    actions: Vec<(&str, &str, &str)>,
    sources: Vec<(&str, &str)>,
    targets: Vec<(&str, &str)>,
) -> TempDir {
    setup_workspace_with_extension("", actions, sources, targets)
}

fn setup_workspace_with_extension(
    refs_extension: &str,
    actions: Vec<(&str, &str, &str)>,
    sources: Vec<(&str, &str)>,
    targets: Vec<(&str, &str)>,
) -> TempDir {
    let config = Configuration {
        workspace: WorkspaceOptions {
            path: "".to_string(),
            ..Default::default()
        },
        markdown: MarkdownOptions {
            refs_extension: refs_extension.to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    setup_workspace_with_config(config, actions, sources, targets)
}

fn setup_workspace_with_config(
    mut config: Configuration,
    actions: Vec<(&str, &str, &str)>,
    sources: Vec<(&str, &str)>,
    targets: Vec<(&str, &str)>,
) -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    for (key_template, action_name, document_template) in actions {
        config.actions.insert(
            action_name.to_string(),
            ActionDefinition::Attach(Attach {
                title: "Title".to_string(),
                key_template: key_template.to_string(),
                document_template: document_template.to_string(),
            }),
        );
    }

    create_dir_all(temp_path.join(".iwe")).expect("Failed to create .iwe directory");
    let config_content = toml::to_string(&config).expect("Failed to serialize config");
    write(temp_path.join(".iwe").join("config.toml"), config_content).expect("Should write config");

    for (key, content) in sources.into_iter().chain(targets) {
        let path = temp_path.join(format!("{}.md", key));
        if let Some(parent) = path.parent() {
            create_dir_all(parent).expect("Should create parent dir");
        }
        write(path, content).expect("Should write file");
    }

    temp_dir
}

fn run_attach(work_dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    let mut command = Command::new(crate::common::get_iwe_binary_path());
    command.arg("attach").current_dir(work_dir);

    for arg in args {
        command.arg(arg);
    }

    command.output().expect("Failed to execute iwe attach")
}

#[test]
fn attach_list_prints_actions_sorted_by_name() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    create_dir_all(temp_path.join(".iwe")).expect("Failed to create .iwe directory");
    write(
        temp_path.join(".iwe").join("config.toml"),
        indoc! {r#"
            [markdown]
            refs_extension = ""

            [actions.gamma]
            type = "attach"
            title = "Gamma"
            key_template = "gamma-target"
            document_template = "{{content}}"

            [actions.alpha]
            type = "attach"
            title = "Alpha"
            key_template = "alpha-target"
            document_template = "{{content}}"

            [actions.delta]
            type = "sort"
            title = "Delta"

            [actions.beta]
            type = "attach"
            title = "Beta"
            key_template = "beta-target"
            document_template = "{{content}}"
        "#},
    )
    .expect("Should write config");

    let output = run_attach(temp_path, &["--list"]);

    assert!(
        output.status.success(),
        "attach --list should succeed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "alpha\tAlpha\talpha-target\nbeta\tBeta\tbeta-target\ngamma\tGamma\tgamma-target\n"
    );
}
