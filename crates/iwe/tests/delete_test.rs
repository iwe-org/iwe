use diwe::config::{Configuration, MarkdownOptions, RefsText, WorkspaceOptions};
use indoc::indoc;
use std::fs::{create_dir_all, read_to_string, write};
use std::process::Command;
use tempfile::TempDir;

#[test]
fn test_delete_basic() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "a",
            indoc! {"
            # Doc A

            [Link to B](b)
        "},
        ),
        (
            "b",
            indoc! {"
            # Doc B

            Content here
        "},
        ),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b"]);
    assert!(output.status.success(), "Delete command should succeed");

    assert!(!temp_path.join("b.md").exists(), "File should be deleted");

    let a_content = read_to_string(temp_path.join("a.md")).unwrap();
    assert_eq!(a_content, "# Doc A\n");
}

#[test]
fn test_delete_accepts_the_key_flag() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Doc A"), ("b", "# Doc B")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["-k", "b", "--expect", "1"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!temp_path.join("b.md").exists());

    let conflicting = run_delete_command(temp_path, &["a", "-k", "a"]);
    assert!(!conflicting.status.success());
    assert!(temp_path.join("a.md").exists());
}

#[test]
fn test_delete_removes_multiple_inclusion_edges() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "a",
            indoc! {"
            # Doc A

            [Link 1](b)

            [Link 2](b)
        "},
        ),
        ("b", "# Doc B"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b"]);
    assert!(output.status.success());

    let a_content = read_to_string(temp_path.join("a.md")).unwrap();
    assert_eq!(a_content, "# Doc A\n");
}

#[test]
fn test_delete_updates_reference_edges() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "a",
            indoc! {"
            # Doc A

            Some text with [inline link](b) in it.
        "},
        ),
        ("b", "# Doc B"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b"]);
    assert!(output.status.success());

    let a_content = read_to_string(temp_path.join("a.md")).unwrap();
    assert_eq!(
        a_content,
        indoc! {"
            # Doc A

            Some text with Doc B in it.
        "}
    );
}

#[test]
fn test_delete_updates_multiple_files() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "a",
            indoc! {"
            # Doc A

            [link](target)
        "},
        ),
        (
            "b",
            indoc! {"
            # Doc B

            [another link](target)
        "},
        ),
        ("target", "# Target"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["target"]);
    assert!(output.status.success());

    let a_content = read_to_string(temp_path.join("a.md")).unwrap();
    let b_content = read_to_string(temp_path.join("b.md")).unwrap();

    assert_eq!(a_content, "# Doc A\n");
    assert_eq!(b_content, "# Doc B\n");
}

#[test]
fn test_delete_filter_removes_every_link_to_sibling_documents() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "parent",
            indoc! {"
            # Parent

            [First](first)

            [Second](second)

            [Third](third)

            Text with [First](first) and [Second](second).
        "},
        ),
        ("first", "# First"),
        ("second", "# Second"),
        ("third", "# Third"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["--filter", "$key: { $in: [first, second] }"]);
    assert!(output.status.success());

    assert_eq!(
        read_to_string(temp_path.join("parent.md")).unwrap(),
        indoc! {"
            # Parent

            [Third](third)

            Text with First and Second.
        "}
    );
    assert!(!temp_path.join("first.md").exists());
    assert!(!temp_path.join("second.md").exists());
}

#[test]
fn test_delete_filter_skips_cleanup_inside_deleted_documents() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "first",
            indoc! {"
            # First

            [Second](second)
        "},
        ),
        ("second", "# Second"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(
        temp_path,
        &["--filter", "$key: { $in: [first, second] }", "--keys"],
    );
    assert!(output.status.success());

    assert_eq!(String::from_utf8_lossy(&output.stdout), "first\nsecond\n");
    assert!(!temp_path.join("first.md").exists());
    assert!(!temp_path.join("second.md").exists());
}

#[test]
fn test_delete_nonexistent_key() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Doc A")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["nonexistent"]);
    assert!(!output.status.success(), "Should fail for nonexistent key");

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr, "Error: Document 'nonexistent' not found\n");
}

#[test]
fn test_delete_dry_run() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "a",
            indoc! {"
            # Doc A

            [link](b)
        "},
        ),
        ("b", "# Doc B"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b", "--dry-run"]);
    assert!(output.status.success());

    assert!(temp_path.join("b.md").exists(), "File should still exist");

    let a_content = read_to_string(temp_path.join("a.md")).unwrap();
    assert_eq!(
        a_content,
        indoc! {"
            # Doc A

            [link](b)
        "}
    );
}

#[test]
fn test_delete_filter_empty_mapping_dry_run_lists_only_literal_match() {
    let temp_dir = setup_workspace_with_docs(vec![
        ("first", "---\nstatus: {}\n---\n\n# First\n"),
        ("second", "---\nstatus: draft\n---\n\n# Second\n"),
        ("third", "# Third\n"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(
        temp_path,
        &["--filter", "status: {}", "--keys", "--dry-run"],
    );
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, "first\n");
}

#[test]
fn test_delete_keeps_fragment_only_link_in_child_document() {
    let temp_dir = setup_workspace_with_docs(vec![("notes", "# Notes\n")]);
    let temp_path = temp_dir.path();
    let content = indoc! {"
        # Sub

        [Intro](#intro)
    "};
    create_dir_all(temp_path.join("notes")).unwrap();
    write(temp_path.join("notes").join("sub.md"), content).unwrap();

    let output = run_delete_command(temp_path, &["notes", "--keys"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, "notes\n");

    let sub_content = read_to_string(temp_path.join("notes").join("sub.md")).unwrap();
    assert_eq!(sub_content, content);
}

#[test]
fn test_delete_keys_output() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "[link](b)"), ("b", "# Doc B")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b", "--keys", "--dry-run"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, "a\nb\n");
}

#[test]
fn test_delete_quiet_mode() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "[link](b)"), ("b", "# Doc B")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b", "--quiet"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.trim().is_empty(),
        "Quiet mode should suppress output"
    );
}

#[test]
fn test_delete_preserves_other_content() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "a",
            indoc! {"
            # Doc A

            Some content before.

            [link](b)

            Some content after.

            ## Section

            More content.
        "},
        ),
        ("b", "# Doc B"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b"]);
    assert!(output.status.success());

    let a_content = read_to_string(temp_path.join("a.md")).unwrap();
    assert_eq!(
        a_content,
        indoc! {"
            # Doc A

            Some content before.

            Some content after.

            ## Section

            More content.
        "}
    );
}

#[test]
fn document_expect_violation_aborts_without_deleting() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha"), ("b", "# Beta")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["--filter", "{}", "--expect", "1"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr,
        indoc! {"
            error: delete expects 1 document, matched 2
              a › Alpha
              b › Beta
            hint: adjust the filter or raise expect
        "}
    );
    assert!(temp_path.join("a.md").exists());
    assert!(temp_path.join("b.md").exists());
}

#[test]
fn strict_without_expect_aborts_without_deleting() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["--filter", "{}", "--strict"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr,
        indoc! {"
            error: --strict requires the document-level --expect guard; missing: document-level --expect
            hint: state the expected count — 1 for a precision edit, '{ min: 1 }' for a bulk delete that must match, '{ min: 0 }' when zero is acceptable
        "}
    );
    assert!(temp_path.join("a.md").exists());
}

#[test]
fn strict_with_expect_deletes() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha"), ("b", "# Beta")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(
        temp_path,
        &["--filter", "{}", "--strict", "--expect", "{ max: 5 }"],
    );
    assert!(output.status.success());
    assert!(!temp_path.join("a.md").exists());
    assert!(!temp_path.join("b.md").exists());
}

#[test]
fn test_delete_unlinks_table_cell_links() {
    let temp_dir = setup_workspace_with_docs(vec![
        (
            "a",
            indoc! {"
            # Doc A

            Prose link to [Doc B](b).

            | Name | Link         |
            | ---- | ------------ |
            | row  | [Doc B](b)   |
        "},
        ),
        ("b", "# Doc B\n"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["b"]);
    assert!(output.status.success());

    let a_content = read_to_string(temp_path.join("a.md")).unwrap();
    assert_eq!(
        a_content,
        indoc! {"
            # Doc A

            Prose link to Doc B.

            | Name | Link  |
            | ---- | ----- |
            | row  | Doc B |
        "}
    );
}

#[test]
fn test_delete_prefers_the_key_that_keeps_its_extension() {
    let temp_dir = setup_workspace_with_docs(vec![
        ("page", "# Page\n"),
        ("page.md", "# Other\n"),
        ("linker", "# Linker\n\n[Page](page)\n"),
    ]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["page.md"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(!temp_path.join("page.md.md").exists());
    assert_eq!(
        read_to_string(temp_path.join("page.md")).unwrap(),
        "# Page\n"
    );
    assert_eq!(
        read_to_string(temp_path.join("linker.md")).unwrap(),
        "# Linker\n\n[Page](page)\n"
    );
}

#[test]
fn test_delete_strips_the_extension_when_no_such_key_exists() {
    let temp_dir = setup_workspace_with_docs(vec![("page", "# Page\n"), ("other", "# Other\n")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["page.md"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(!temp_path.join("page.md").exists());
    assert_eq!(
        read_to_string(temp_path.join("other.md")).unwrap(),
        "# Other\n"
    );
}

fn setup_workspace_with_docs(docs: Vec<(&str, &str)>) -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    for (key, content) in docs {
        write(temp_path.join(format!("{}.md", key)), content).expect("Should write file");
    }

    temp_dir
}

fn setup_iwe_config(temp_path: &std::path::Path) {
    create_dir_all(temp_path.join(".iwe")).expect("Failed to create .iwe directory");

    let config = Configuration {
        workspace: WorkspaceOptions {
            path: "".to_string(),
            ..Default::default()
        },
        markdown: MarkdownOptions {
            refs_extension: "".to_string(),
            refs_text: RefsText::Normalize,
            ..Default::default()
        },
        ..Default::default()
    };

    let config_content = toml::to_string(&config).expect("Failed to serialize config");
    write(temp_path.join(".iwe").join("config.toml"), config_content).expect("Should write config");
}

fn run_delete_command(work_dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    let mut command = Command::new(crate::common::get_iwe_binary_path());
    command.arg("delete").current_dir(work_dir);

    for arg in args {
        command.arg(arg);
    }

    command.output().expect("Failed to execute iwe delete")
}

#[test]
fn document_expect_violation_fails_a_dry_run() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha"), ("b", "# Beta")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["--filter", "{}", "--expect", "1", "--dry-run"]);
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        indoc! {"
            error: delete expects 1 document, matched 2
              a › Alpha
              b › Beta
            hint: adjust the filter or raise expect
        "}
    );
}

#[test]
fn filter_matching_nothing_passes_expect_zero() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(
        temp_path,
        &["--filter", "status: draft", "--strict", "--expect", "0"],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "No documents matched\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(read_to_string(temp_path.join("a.md")).unwrap(), "# Alpha");
}

#[test]
fn filter_matching_nothing_fails_expect_one() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["--filter", "status: draft", "--expect", "1"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "error: delete expects 1 document, matched 0\nhint: adjust the filter or raise expect\n"
    );
    assert!(temp_path.join("a.md").exists());
}

#[test]
fn filter_matching_nothing_reports_no_matches() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &["--filter", "status: draft"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "No documents matched\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");

    let dry_run = run_delete_command(temp_path, &["--filter", "status: draft", "--dry-run"]);
    assert_eq!(dry_run.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&dry_run.stdout),
        "No documents matched\n"
    );

    let keys = run_delete_command(temp_path, &["--filter", "status: draft", "-f", "keys"]);
    assert_eq!(keys.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&keys.stdout), "");

    let quiet = run_delete_command(temp_path, &["--filter", "status: draft", "--quiet"]);
    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&quiet.stdout), "");

    assert!(temp_path.join("a.md").exists());
}

#[test]
fn delete_without_key_or_filter_fails() {
    let temp_dir = setup_workspace_with_docs(vec![("a", "# Alpha")]);
    let temp_path = temp_dir.path();

    let output = run_delete_command(temp_path, &[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "Error: provide a KEY (positional or -k) or --filter\n"
    );
    assert!(temp_path.join("a.md").exists());
}
