use diwe::config::{Configuration, FormattingOptions, MarkdownOptions, RefsText, WorkspaceOptions};
use indoc::indoc;
use std::fs::{create_dir_all, read_to_string, write};
use std::process::Command;
use tempfile::TempDir;

#[test]
fn test_normalize_basic_formatting() {
    let temp_dir = setup_test_workspace_with_unformatted_content();
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let content =
        read_to_string(temp_path.join("test.md")).expect("Should be able to read normalized file");

    assert!(
        !content.trim().is_empty(),
        "Normalized content should not be empty"
    );

    assert!(
        content.contains("Header") || content.contains("#"),
        "Should contain header content"
    );
}

#[test]
fn test_normalize_preserves_content() {
    let temp_dir = setup_test_workspace_with_content();
    let temp_path = temp_dir.path();

    let _original_content =
        read_to_string(temp_path.join("test.md")).expect("Should be able to read original file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let normalized_content =
        read_to_string(temp_path.join("test.md")).expect("Should be able to read normalized file");

    assert!(normalized_content.contains("This is a test document"));
    assert!(normalized_content.contains("Some content here"));
}

#[test]
fn test_normalize_multiple_files() {
    let temp_dir = setup_complex_test_workspace();
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    assert!(temp_path.join("file1.md").exists());
    assert!(temp_path.join("file2.md").exists());
    assert!(temp_path.join("subdirectory").join("nested.md").exists());

    let file1_content = read_to_string(temp_path.join("file1.md")).expect("Should read file1");
    let file2_content = read_to_string(temp_path.join("file2.md")).expect("Should read file2");

    assert!(file1_content.contains("File 1 content"));
    assert!(file2_content.contains("File 2 content"));
}

#[test]
fn test_normalize_empty_workspace() {
    let temp_dir = setup_empty_workspace();
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(
        output.status.success(),
        "Normalize should succeed even with empty workspace"
    );

    let stderr = String::from_utf8(output.stderr).expect("Valid UTF-8 stderr");
    assert!(
        !stderr.contains("ERROR") && !stderr.contains("error:"),
        "Should not produce errors with empty workspace"
    );
}

#[test]
fn test_normalize_with_links() {
    let temp_dir = setup_test_workspace_with_links();
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let content = read_to_string(temp_path.join("main.md")).expect("Should read main file");

    assert!(
        content.contains("[") && content.contains("]"),
        "Should preserve links"
    );
}

#[test]
fn test_normalize_with_lists() {
    let temp_dir = setup_test_workspace_with_lists();
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let content = read_to_string(temp_path.join("lists.md")).expect("Should read lists file");

    assert!(
        content.contains("- ") || content.contains("* "),
        "Should contain list items"
    );
}

#[test]
fn test_normalize_named_key_without_config() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    write(temp_path.join("test.md"), "Header\n======\nSome content\n")
        .expect("Should write test file");

    let output = Command::new(crate::common::get_iwe_binary_path())
        .args(["normalize", "-k", "test"])
        .current_dir(temp_path)
        .output()
        .expect("Failed to execute iwe normalize");

    assert!(output.status.success());
    assert_eq!(
        read_to_string(temp_path.join("test.md")).unwrap(),
        "# Header\n\nSome content\n"
    );
}

#[test]
fn test_normalize_with_verbose_flag() {
    let temp_dir = setup_test_workspace_with_content();
    let temp_path = temp_dir.path();

    let output = Command::new(crate::common::get_iwe_binary_path())
        .arg("normalize")
        .arg("--verbose")
        .arg("1")
        .current_dir(temp_path)
        .output()
        .expect("Failed to execute iwe normalize");

    assert!(
        output.status.success(),
        "Normalize with verbose flag should succeed"
    );
}

#[test]
fn test_normalize_updates_link_titles() {
    let temp_dir = setup_test_workspace_with_outdated_links(RefsText::Normalize);
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let content = read_to_string(temp_path.join("main.md")).expect("Should read main file");

    assert_eq!(
        content,
        indoc! {"
            # Main Document

            This document links to [Updated Title](target).
        "}
    );
}

#[test]
fn test_normalize_preserves_link_titles_by_default() {
    let temp_dir = setup_test_workspace_with_outdated_links(RefsText::Preserve);
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let content = read_to_string(temp_path.join("main.md")).expect("Should read main file");

    assert_eq!(
        content,
        indoc! {"
            # Main Document

            This document links to [Old Title](target).
        "}
    );
}

#[test]
fn test_normalize_preserves_file_structure() {
    let temp_dir = setup_complex_test_workspace();
    let temp_path = temp_dir.path();

    let files_before = count_markdown_files(temp_path);

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let files_after = count_markdown_files(temp_path);

    assert_eq!(
        files_before, files_after,
        "File count should remain the same after normalization"
    );
}

#[test]
fn test_invalid_config_error_message() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    create_dir_all(temp_path.join(".iwe")).unwrap();
    write(
        temp_path.join(".iwe").join("config.toml"),
        "[markdown]\n[markdown]\n",
    )
    .unwrap();

    let output = run_normalize_command(temp_path);
    assert!(!output.status.success(), "Should fail with invalid config");

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Error:"), "Should report error: {}", stderr);
    assert!(!stderr.contains("panicked"), "Should not panic: {}", stderr);
}

fn setup_test_workspace_with_content() -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    let markdown_content = indoc! {"
        # Test Document

        This is a test document with some content.

        ## Section 1

        Some content here.

        ### Subsection

        More content.
    "};

    write(temp_path.join("test.md"), markdown_content).expect("Should write test file");

    temp_dir
}

fn setup_test_workspace_with_unformatted_content() -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    let unformatted_content = indoc! {"
        # Header 1

        This is a test document with some content.

        ## Header 2

        Some content here with more text.

        ### Subsection

        More detailed content.
    "};

    write(temp_path.join("test.md"), unformatted_content).expect("Should write test file");

    temp_dir
}

fn setup_complex_test_workspace() -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    let file1_content = indoc! {"
        # File 1

        File 1 content here.

        ## Section A

        Content A.
    "};

    let file2_content = indoc! {"
        # File 2

        File 2 content here.

        ## Section B

        Content B.
    "};

    let nested_content = indoc! {"
        # Nested File

        Nested content here.
    "};

    write(temp_path.join("file1.md"), file1_content).expect("Should write file1");
    write(temp_path.join("file2.md"), file2_content).expect("Should write file2");

    create_dir_all(temp_path.join("subdirectory")).expect("Should create subdirectory");
    write(
        temp_path.join("subdirectory").join("nested.md"),
        nested_content,
    )
    .expect("Should write nested file");

    temp_dir
}

fn setup_test_workspace_with_links() -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    let main_content = indoc! {"
        # Main Document

        This document links to [target](target.md).

        ## Section

        Some content.
    "};

    let target_content = indoc! {"
        # Target Document

        This is the target of the link.
    "};

    write(temp_path.join("main.md"), main_content).expect("Should write main file");
    write(temp_path.join("target.md"), target_content).expect("Should write target file");

    temp_dir
}

fn setup_test_workspace_with_lists() -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    let lists_content = indoc! {"
        # Lists Document

        Unordered list:
        * Item 1
        * Item 2
          * Nested item 1
          * Nested item 2

        Ordered list:
        1. First item
        2. Second item
    "};

    write(temp_path.join("lists.md"), lists_content).expect("Should write lists file");

    temp_dir
}

fn setup_test_workspace_with_outdated_links(refs_text: RefsText) -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config_with_refs_text(temp_path, refs_text);

    let main_content = indoc! {"
        # Main Document

        This document links to [Old Title](target.md).
    "};

    let target_content = indoc! {"
        # Updated Title

        This is the target with an updated title.
    "};

    write(temp_path.join("main.md"), main_content).expect("Should write main file");
    write(temp_path.join("target.md"), target_content).expect("Should write target file");

    temp_dir
}

fn setup_empty_workspace() -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    temp_dir
}

#[test]
fn normalize_keeps_footnotes_and_is_stable() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);

    write(
        temp_path.join("note.md"),
        indoc! {"
            # Note

            Some text.[^n] More text.[^long]

            [^n]: word

            [^long]: First paragraph
            continued.

                Second paragraph.
        "},
    )
    .expect("Should write note file");

    let expected = indoc! {"
        # Note

        Some text.[^n] More text.[^long]

        [^n]: word

        [^long]: First paragraph continued.

            Second paragraph.
    "};

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");
    assert_eq!(
        expected,
        read_to_string(temp_path.join("note.md")).expect("Should read note file")
    );

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");
    assert_eq!(
        expected,
        read_to_string(temp_path.join("note.md")).expect("Should read note file")
    );
}

fn setup_iwe_config(temp_path: &std::path::Path) {
    setup_iwe_config_with_formatting(temp_path, FormattingOptions::default());
}

fn setup_iwe_config_with_refs_text(temp_path: &std::path::Path, refs_text: RefsText) {
    create_dir_all(temp_path.join(".iwe")).expect("Failed to create .iwe directory");

    let config = Configuration {
        workspace: WorkspaceOptions {
            path: "".to_string(),
            ..Default::default()
        },
        markdown: MarkdownOptions {
            refs_extension: "".to_string(),
            refs_text,
            ..Default::default()
        },
        ..Default::default()
    };

    let config_content = toml::to_string(&config).expect("Failed to serialize config to TOML");
    write(temp_path.join(".iwe").join("config.toml"), config_content)
        .expect("Should write config file");
}

fn setup_iwe_config_with_formatting(temp_path: &std::path::Path, formatting: FormattingOptions) {
    create_dir_all(temp_path.join(".iwe")).expect("Failed to create .iwe directory");

    let config = Configuration {
        workspace: WorkspaceOptions {
            path: "".to_string(),
            ..Default::default()
        },
        markdown: MarkdownOptions {
            refs_extension: "".to_string(),
            formatting,
            ..Default::default()
        },
        ..Default::default()
    };

    let config_content = toml::to_string(&config).expect("Failed to serialize config to TOML");

    write(temp_path.join(".iwe").join("config.toml"), config_content)
        .expect("Should write config file");
}

fn count_markdown_files(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .map(|ext| ext == "md")
                .unwrap_or(false)
        })
        .count()
}

fn modified_at(path: &std::path::Path) -> std::time::SystemTime {
    std::fs::metadata(path).unwrap().modified().unwrap()
}

fn backdate(path: &std::path::Path) -> std::time::SystemTime {
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(past)
        .unwrap();
    modified_at(path)
}

#[test]
fn test_normalize_leaves_already_normalized_files_untouched() {
    let temp_dir = setup_test_workspace_with_content();
    let temp_path = temp_dir.path();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let file_path = temp_path.join("test.md");
    let content = read_to_string(&file_path).expect("Should read normalized file");
    let stamp = backdate(&file_path);

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    assert_eq!(
        modified_at(&file_path),
        stamp,
        "a document that normalizing does not change must keep its modification time"
    );
    assert_eq!(read_to_string(&file_path).unwrap(), content);
}

#[test]
fn test_normalize_writes_only_the_files_it_changes() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    write(temp_path.join("one.md"), "# One\n").expect("Should write file");
    write(temp_path.join("two.md"), "#    Two\n\n\n\nbody\n").expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    let formatted = temp_path.join("one.md");
    let unformatted = temp_path.join("two.md");
    let formatted_stamp = backdate(&formatted);
    let unformatted_stamp = backdate(&unformatted);

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize command should succeed");

    assert_eq!(
        modified_at(&formatted),
        formatted_stamp,
        "an unchanged document must keep its modification time"
    );
    assert_eq!(
        modified_at(&unformatted),
        unformatted_stamp,
        "a document normalized on the first run is unchanged on the second"
    );
}

fn run_normalize_command(work_dir: &std::path::Path) -> std::process::Output {
    Command::new(crate::common::get_iwe_binary_path())
        .arg("normalize")
        .current_dir(work_dir)
        .output()
        .expect("Failed to execute iwe normalize")
}

#[test]
fn test_normalize_preserves_crlf_frontmatter() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    write(
        temp_path.join("crlf.md"),
        "---\r\ntitle: Windows\r\nstatus: draft\r\n---\r\n\r\n# Body\r\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success());

    let content = read_to_string(temp_path.join("crlf.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            ---
            title: Windows
            status: draft
            ---

            # Body
        "}
    );
}

#[test]
fn test_normalize_preserves_bom_frontmatter() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    write(
        temp_path.join("bom.md"),
        "\u{FEFF}---\ntitle: BOM\n---\n\n# Body\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success());

    let content = read_to_string(temp_path.join("bom.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            ---
            title: BOM
            ---

            # Body
        "}
    );
}

#[test]
fn test_normalize_preserves_bom_crlf_frontmatter() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    write(
        temp_path.join("both.md"),
        "\u{FEFF}---\r\ntitle: Both\r\n---\r\n\r\n# Body\r\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success());

    let content = read_to_string(temp_path.join("both.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            ---
            title: Both
            ---

            # Body
        "}
    );
}

#[test]
fn test_normalize_empty_frontmatter() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    write(temp_path.join("empty-fm.md"), "---\n---\n\n# Heading\n").expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success());

    let content = read_to_string(temp_path.join("empty-fm.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            ---
            {}
            ---

            # Heading
        "}
    );
}

#[test]
fn test_normalize_wraps_paragraph_and_preserves_breaks() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config_with_formatting(
        temp_path,
        FormattingOptions {
            wrap_column: Some(40),
            preserve_line_breaks: Some(true),
            ..Default::default()
        },
    );

    write(
        temp_path.join("wrapped.md"),
        "alpha beta gamma delta epsilon zeta eta theta\\\niota kappa lambda mu nu xi omicron pi rho\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize should succeed");

    let content = read_to_string(temp_path.join("wrapped.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            alpha beta gamma delta epsilon zeta eta
            theta\\
            iota kappa lambda mu nu xi omicron pi
            rho
        "},
    );
}

#[test]
fn test_normalize_preserves_hard_breaks_by_default() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);

    write(
        temp_path.join("breaks.md"),
        "# Title\n\nfirst line  \nsecond line\n\nthird line\\\nfourth line\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize should succeed");

    let content = read_to_string(temp_path.join("breaks.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            # Title

            first line\\
            second line

            third line\\
            fourth line
        "},
    );
}

#[test]
fn test_normalize_preserves_newlines() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config_with_formatting(
        temp_path,
        FormattingOptions {
            preserve_newlines: Some(true),
            ..Default::default()
        },
    );

    write(
        temp_path.join("notes.md"),
        "first line\nsecond line\nthird line\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize should succeed");

    let content = read_to_string(temp_path.join("notes.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            first line
            second line
            third line
        "},
    );
}

#[test]
fn test_normalize_header_levels() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config_with_formatting(
        temp_path,
        FormattingOptions {
            normalize_header_levels: Some(true),
            ..Default::default()
        },
    );

    write(
        temp_path.join("notes.md"),
        "## first\n\ntext\n\n#### second\n\ntext\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize should succeed");

    let content = read_to_string(temp_path.join("notes.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            # first

            text

            ## second

            text
        "},
    );
}

#[test]
fn test_normalize_keeps_link_to_parent_hub() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);
    create_dir_all(temp_path.join("a")).expect("Should create directory");

    write(temp_path.join("a.md"), "# Doc A\n\n[Doc B](a/b)\n").expect("Should write file");
    write(
        temp_path.join("a").join("b.md"),
        "# Doc B\n\nSee the parent [Doc A](../a) for context.\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize should succeed");

    let content = read_to_string(temp_path.join("a").join("b.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            # Doc B

            See the parent [Doc A](../a) for context.
        "},
    );
}

#[test]
fn test_normalize_keeps_directory_links_and_formatted_link_text() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    create_dir_all(temp_path.join(".iwe")).expect("Failed to create .iwe directory");
    write(
        temp_path.join(".iwe").join("config.toml"),
        indoc! {r#"
            format = "markdown"
            version = 4

            [workspace]
            path = ""

            [markdown]
            refs_extension = ".md"
        "#},
    )
    .expect("Should write config file");
    create_dir_all(temp_path.join("guides")).expect("Should create directory");

    write(
        temp_path.join("readme.md"),
        indoc! {"
            # Readme

            See [`guides/`](guides/) and [the **setup** guide](setup.md) first.

            [`setup`](setup.md)
        "},
    )
    .expect("Should write file");
    write(temp_path.join("setup.md"), "# Setup\n").expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize should succeed");

    let content = read_to_string(temp_path.join("readme.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            # Readme

            See [`guides/`](guides/) and [the **setup** guide](setup.md) first.

            [`setup`](setup.md)
        "},
    );
}

#[test]
fn test_normalize_keeps_link_to_grandparent_hub() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    setup_iwe_config(temp_path);
    create_dir_all(temp_path.join("a").join("b")).expect("Should create directory");

    write(temp_path.join("a.md"), "# Doc A\n\n[Doc C](a/b/c)\n").expect("Should write file");
    write(temp_path.join("a").join("b.md"), "# Doc B\n").expect("Should write file");
    write(
        temp_path.join("a").join("b").join("c.md"),
        "# Doc C\n\nUp to [Doc A](../../a) and [Doc B](../b).\n",
    )
    .expect("Should write file");

    let output = run_normalize_command(temp_path);
    assert!(output.status.success(), "Normalize should succeed");

    let content = read_to_string(temp_path.join("a").join("b").join("c.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            # Doc C

            Up to [Doc A](../../a) and [Doc B](../b).
        "},
    );
}

fn run_normalize_keys(work_dir: &std::path::Path, keys: &[&str]) -> std::process::Output {
    let mut command = Command::new(crate::common::get_iwe_binary_path());
    command.arg("normalize");
    for key in keys {
        command.arg("-k").arg(key);
    }
    command
        .current_dir(work_dir)
        .output()
        .expect("Failed to execute iwe normalize -k")
}

#[test]
fn scoped_normalize_rewrites_only_the_named_document() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);

    write(temp_path.join("named.md"), "#  Named\n\n*  one\n*  two\n").expect("Should write file");
    write(temp_path.join("other.md"), "#  Other\n\n*  three\n").expect("Should write file");

    let output = run_normalize_keys(temp_path, &["named"]);
    assert!(output.status.success());

    assert_eq!(
        read_to_string(temp_path.join("named.md")).unwrap(),
        indoc! {"
            # Named

            - one
            - two
        "},
    );
    assert_eq!(
        read_to_string(temp_path.join("other.md")).unwrap(),
        "#  Other\n\n*  three\n",
    );
}

#[test]
fn scoped_normalize_prints_the_paths_it_changed() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);

    write(temp_path.join("messy.md"), "#  Messy\n\n*  one\n").expect("Should write file");
    write(temp_path.join("clean.md"), "# Clean\n\n- one\n").expect("Should write file");

    let output = run_normalize_keys(temp_path, &["messy", "clean"]);
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("Valid UTF-8");
    assert_eq!(stdout.lines().count(), 1);
    assert!(stdout.trim().ends_with("messy.md"));
}

#[test]
fn scoped_normalize_leaves_frontmatter_exactly_as_written() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);

    write(
        temp_path.join("stamped.md"),
        "---\ncreated: \"2026-08-25 10:00\"\n---\n\n#  Stamped\n\n*  one\n",
    )
    .expect("Should write file");

    let output = run_normalize_keys(temp_path, &["stamped"]);
    assert!(output.status.success());

    assert_eq!(
        read_to_string(temp_path.join("stamped.md")).unwrap(),
        indoc! {"
            ---
            created: \"2026-08-25 10:00\"
            ---

            # Stamped

            - one
        "},
    );
}

#[test]
fn scoped_normalize_is_idempotent() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);

    write(temp_path.join("doc.md"), "#  Doc\n\n*  one\n").expect("Should write file");

    assert!(run_normalize_keys(temp_path, &["doc"]).status.success());
    let once = read_to_string(temp_path.join("doc.md")).unwrap();

    let output = run_normalize_keys(temp_path, &["doc"]);
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(read_to_string(temp_path.join("doc.md")).unwrap(), once);
}

#[test]
fn scoped_normalize_refuses_a_key_that_is_not_there() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);

    let output = run_normalize_keys(temp_path, &["missing"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("'missing' not found"));
}

#[test]
fn scoped_normalize_rejects_a_key_outside_the_workspace() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();
    let workspace = temp_path.join("workspace");
    create_dir_all(workspace.join(".iwe")).expect("Failed to create .iwe directory");
    setup_iwe_config(&workspace);
    write(temp_path.join("outside.md"), "#  Outside\n").expect("Should write file");

    let output = run_normalize_keys(&workspace, &["../outside"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "Error: Key '../outside' must stay inside the workspace: no leading '/' and no '..' segments\n"
    );
    assert_eq!(
        read_to_string(temp_path.join("outside.md")).unwrap(),
        "#  Outside\n"
    );
}

#[test]
fn dashes_after_body_do_not_replace_frontmatter() {
    let temp_dir = TempDir::new().expect("tempdir");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);
    write(
        temp_path.join("doc.md"),
        "---\nfield: value\n---\n\n# Heading\n\n---\nother: value\n---\n\nText\n",
    )
    .unwrap();

    let output = run_normalize_command(temp_path);
    assert!(output.status.success());

    assert_eq!(
        read_to_string(temp_path.join("doc.md")).unwrap(),
        indoc! {"
            ---
            field: value
            ---

            # Heading

            ------------------------------------------------------------------------

            ## other: value

            Text
        "}
    );
}

#[test]
fn normalize_outside_a_project_fails_without_writing() {
    let temp_dir = TempDir::new().expect("tempdir");
    let temp_path = temp_dir.path();
    write(temp_path.join("doc.md"), "Title\n=====\n").unwrap();

    let output = run_normalize_command(temp_path);

    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "Error: No IWE project found in the current directory. Run 'iwe init' first, or name the documents to normalize with -k\n"
    );
    assert_eq!(
        read_to_string(temp_path.join("doc.md")).unwrap(),
        "Title\n=====\n"
    );
}

#[test]
fn normalize_keeps_a_tilde_fence_with_a_backtick_in_the_info_string() {
    let temp_dir = TempDir::new().expect("tempdir");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);
    let document = "# Doc\n\n~~~a`b\ncode\n~~~\n";
    write(temp_path.join("doc.md"), document).unwrap();

    let output = run_normalize_command(temp_path);

    assert!(output.status.success());
    assert_eq!(read_to_string(temp_path.join("doc.md")).unwrap(), document);
}

#[test]
fn normalize_keeps_code_block_blank_lines_and_list_start_number() {
    let temp_dir = TempDir::new().expect("tempdir");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);
    let document = "# Doc\n\n```\n\nlet value = 1;\n\n```\n\n3. alpha\n4. beta\n";
    write(temp_path.join("doc.md"), document).unwrap();

    let output = run_normalize_command(temp_path);

    assert!(output.status.success());
    assert_eq!(read_to_string(temp_path.join("doc.md")).unwrap(), document);
}

#[test]
fn normalize_keeps_heading_levels_as_written() {
    let temp_dir = TempDir::new().expect("tempdir");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);
    let document = "## First\n\ntext\n\n#### Second\n\ntext\n";
    write(temp_path.join("doc.md"), document).unwrap();

    let output = run_normalize_command(temp_path);

    assert!(output.status.success());
    assert_eq!(read_to_string(temp_path.join("doc.md")).unwrap(), document);
}

#[test]
fn normalize_keeps_heading_levels_after_frontmatter() {
    let temp_dir = TempDir::new().expect("tempdir");
    let temp_path = temp_dir.path();
    setup_iwe_config(temp_path);
    let document = "---\ntitle: Doc\n---\n\n## First\n\ntext\n\n### Second\n\ntext\n";
    write(temp_path.join("doc.md"), document).unwrap();

    let output = run_normalize_command(temp_path);

    assert!(output.status.success());
    assert_eq!(read_to_string(temp_path.join("doc.md")).unwrap(), document);
}
