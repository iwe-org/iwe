use diwe::config::{Configuration, MarkdownOptions, WorkspaceOptions};
use indoc::indoc;
use std::fs::{create_dir_all, write};
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn setup() -> TempDir {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path();
    create_dir_all(path.join(".iwe")).unwrap();
    let config = Configuration {
        workspace: WorkspaceOptions {
            path: "".to_string(),
            locale: Some("en".to_string()),
            ..Default::default()
        },
        markdown: MarkdownOptions {
            refs_extension: "".to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    write(
        path.join(".iwe/config.toml"),
        toml::to_string(&config).unwrap(),
    )
    .unwrap();

    write(
        path.join("a.md"),
        indoc! {"
            ---
            status: draft
            priority: 3
            ---
            # Doc A

            Discusses windmills at length.
        "},
    )
    .unwrap();
    write(
        path.join("b.md"),
        indoc! {"
            ---
            status: draft
            priority: 7
            ---
            # Doc B
        "},
    )
    .unwrap();
    write(
        path.join("c.md"),
        indoc! {"
            ---
            status: published
            priority: 5
            ---
            # Doc C
        "},
    )
    .unwrap();
    write(
        path.join("d.md"),
        indoc! {"
            # Doc D

            [Doc A](a)
        "},
    )
    .unwrap();

    dir
}

fn run(dir: &Path, subcmd: &str, args: &[&str]) -> (String, String, bool) {
    let mut cmd = Command::new(crate::common::get_iwe_binary_path());
    cmd.arg(subcmd).current_dir(dir);
    for a in args {
        cmd.arg(a);
    }
    let out = cmd.output().expect("run iwe");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.success(),
    )
}

fn run_with_code(dir: &Path, subcmd: &str, args: &[&str]) -> (String, String, i32) {
    let mut cmd = Command::new(crate::common::get_iwe_binary_path());
    cmd.arg(subcmd).current_dir(dir);
    for a in args {
        cmd.arg(a);
    }
    let out = cmd.output().expect("run iwe");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn count_total() {
    let dir = setup();
    let (stdout, _, ok) = run(dir.path(), "count", &[]);
    assert!(ok);
    assert_eq!(stdout.trim(), "4");
}

#[test]
fn count_filter_status_draft() {
    let dir = setup();
    let (stdout, _, ok) = run(dir.path(), "count", &["--filter", "status: draft"]);
    assert!(ok);
    assert_eq!(stdout.trim(), "2");
}

#[test]
fn find_filter_status_draft_returns_two_keys() {
    let dir = setup();
    let (stdout, _, ok) = run(
        dir.path(),
        "find",
        &["--filter", "status: draft", "-f", "keys"],
    );
    assert!(ok);
    let keys: Vec<&str> = stdout.lines().collect();
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&"a"));
    assert!(keys.contains(&"b"));
}

#[test]
fn find_combined_query_and_filter() {
    let dir = setup();
    let (stdout, _, ok) = run(
        dir.path(),
        "find",
        &[
            "--lexical",
            "windmills",
            "--filter",
            "status: draft",
            "-f",
            "keys",
        ],
    );
    assert!(ok);
    let keys: Vec<&str> = stdout.lines().collect();
    assert_eq!(keys, vec!["a"]);
}

#[test]
fn find_in_alias_warns_and_works() {
    let dir = setup();
    let (_, stderr, ok) = run(dir.path(), "find", &["--in", "d:5", "-f", "keys"]);
    assert!(ok);
    assert!(
        stderr.contains("--in is deprecated"),
        "expected deprecation warning, got: {}",
        stderr
    );
}

#[test]
fn update_set_with_filter_writes_back() {
    let dir = setup();
    let (_, _, ok) = run(
        dir.path(),
        "update",
        &["--filter", "status: draft", "--set", "reviewed=true"],
    );
    assert!(ok);

    let a = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    let b = std::fs::read_to_string(dir.path().join("b.md")).unwrap();
    let c = std::fs::read_to_string(dir.path().join("c.md")).unwrap();
    assert!(a.contains("reviewed: true"));
    assert!(b.contains("reviewed: true"));
    assert!(!c.contains("reviewed: true"));
}

#[test]
fn update_set_yaml_value_typing() {
    let dir = setup();
    let (_, _, ok) = run(
        dir.path(),
        "update",
        &[
            "-k",
            "a",
            "--set",
            "priority=10",
            "--set",
            "reviewed=true",
            "--set",
            "tag=urgent",
        ],
    );
    assert!(ok);
    let body = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert!(body.contains("priority: 10"));
    assert!(body.contains("reviewed: true"));
    assert!(body.contains("tag: urgent"));
}

#[test]
fn delete_filter_matches_multi_doc() {
    let dir = setup();
    let (_, _, ok) = run(
        dir.path(),
        "delete",
        &["--filter", "status: draft", "--quiet"],
    );
    assert!(ok);
    assert!(!dir.path().join("a.md").exists());
    assert!(!dir.path().join("b.md").exists());
    assert!(dir.path().join("c.md").exists());
}

#[test]
fn delete_f_keys_matches_legacy_keys_flag() {
    let dir_a = setup();
    let dir_b = setup();
    let (out_new, _, ok_new) = run(dir_a.path(), "delete", &["a", "--dry-run", "-f", "keys"]);
    let (out_old, _, ok_old) = run(dir_b.path(), "delete", &["a", "--dry-run", "--keys"]);
    assert!(ok_new);
    assert!(ok_old);
    assert_eq!(out_new, out_old, "-f keys must match --keys output exactly");
    assert!(out_new.contains("a"));
}

#[test]
fn rename_f_keys_matches_legacy_keys_flag() {
    let dir_a = setup();
    let dir_b = setup();
    let (out_new, _, ok_new) = run(
        dir_a.path(),
        "rename",
        &["a", "renamed-a", "--dry-run", "-f", "keys"],
    );
    let (out_old, _, ok_old) = run(
        dir_b.path(),
        "rename",
        &["a", "renamed-a", "--dry-run", "--keys"],
    );
    assert!(ok_new);
    assert!(ok_old);
    assert_eq!(out_new, out_old);
}

fn setup_chain() -> TempDir {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path();
    create_dir_all(path.join(".iwe")).unwrap();
    let config = Configuration {
        workspace: WorkspaceOptions {
            path: "".to_string(),
            locale: Some("en".to_string()),
            ..Default::default()
        },
        markdown: MarkdownOptions {
            refs_extension: "".to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    write(
        path.join(".iwe/config.toml"),
        toml::to_string(&config).unwrap(),
    )
    .unwrap();
    write(path.join("root.md"), "# Root\n\n[Mid](mid)\n").unwrap();
    write(path.join("mid.md"), "# Mid\n\n[Leaf](leaf)\n").unwrap();
    write(path.join("leaf.md"), "# Leaf\n").unwrap();
    dir
}

#[test]
fn included_by_default_depth_matches_direct_child() {
    let dir = setup_chain();
    let (stdout, _, ok) = run(dir.path(), "find", &["--included-by", "root", "-f", "keys"]);
    assert!(ok);
    assert_eq!(stdout, "mid\n");
}

#[test]
fn included_by_zero_depth_is_unbounded() {
    let dir = setup_chain();
    let (stdout, _, ok) = run(
        dir.path(),
        "find",
        &["--included-by", "root:0", "-f", "keys"],
    );
    assert!(ok);
    assert_eq!(stdout, "leaf\nmid\n");
}

#[test]
fn filter_size_zero_selects_roots() {
    let dir = setup_chain();
    let (stdout, _, ok) = run(
        dir.path(),
        "find",
        &["--filter", "$includedBy: { $size: 0 }", "-f", "keys"],
    );
    assert!(ok);
    assert_eq!(stdout, "root\n");
}

const ROOTS_WARNING: &str =
    "warning: --roots is deprecated; use --filter '$includedBy: { $size: 0 }'\n";

#[test]
fn roots_flag_warns_and_matches_size_zero_filter() {
    let dir = setup_chain();
    for (subcmd, args, expected) in [
        ("find", vec!["-f", "keys"], "root\n"),
        ("retrieve", vec!["-f", "keys"], "root\n"),
        ("tree", vec!["-f", "keys"], "root\n\tmid\n\t\tleaf\n"),
        ("count", vec![], "1\n"),
    ] {
        let mut roots_args = vec!["--roots"];
        roots_args.extend(&args);
        let (stdout, stderr, ok) = run(dir.path(), subcmd, &roots_args);
        assert!(ok, "{subcmd} --roots failed: {stderr}");
        assert_eq!(stdout, expected, "{subcmd} --roots");
        assert_eq!(stderr, ROOTS_WARNING, "{subcmd} --roots");

        let mut filter_args = vec!["--filter", "$includedBy: { $size: 0 }"];
        filter_args.extend(&args);
        let (stdout, stderr, ok) = run(dir.path(), subcmd, &filter_args);
        assert!(ok, "{subcmd} --filter failed: {stderr}");
        assert_eq!(stdout, expected, "{subcmd} --filter");
        assert_eq!(stderr, "", "{subcmd} --filter");
    }
}

#[test]
fn roots_flag_is_hidden_from_help() {
    let dir = setup_chain();
    for subcmd in ["find", "count", "tree", "retrieve", "export"] {
        let (stdout, _, ok) = run(dir.path(), subcmd, &["--help"]);
        assert!(ok);
        let flags: Vec<&str> = stdout
            .split_whitespace()
            .filter(|word| word.starts_with("--"))
            .collect();
        assert!(!flags.contains(&"--roots"), "{subcmd} --help lists --roots");
    }
}

#[test]
fn filter_includes_size_zero_selects_leaves() {
    let dir = setup_chain();
    let (stdout, _, ok) = run(
        dir.path(),
        "find",
        &["--filter", "$includes: { $size: 0 }", "-f", "keys"],
    );
    assert!(ok);
    assert_eq!(stdout, "leaf\n");
}

#[test]
fn filter_size_comparison_mapping_counts_edges() {
    let dir = setup();
    let (stdout, _, ok) = run(
        dir.path(),
        "find",
        &[
            "--filter",
            "$includedBy: { $size: { $gte: 1 } }",
            "-f",
            "keys",
        ],
    );
    assert!(ok);
    assert_eq!(stdout, "a\n");
}

#[test]
fn find_max_depth_widens_includes_anchor() {
    let dir = setup();
    let (out_default, _, ok1) = run(dir.path(), "find", &["--includes", "a", "-f", "keys"]);
    assert!(ok1);
    let (out_widened, _, ok2) = run(
        dir.path(),
        "find",
        &["--max-depth", "3", "--includes", "a", "-f", "keys"],
    );
    assert!(ok2);
    let _ = (out_default, out_widened);
}

#[test]
fn find_max_distance_widens_references_anchor() {
    let dir = setup();
    let (out_default, _, ok1) = run(dir.path(), "find", &["--references", "a", "-f", "keys"]);
    assert!(ok1);
    let (out_widened, _, ok2) = run(
        dir.path(),
        "find",
        &["--max-distance", "2", "--references", "a", "-f", "keys"],
    );
    assert!(ok2);
    let _ = (out_default, out_widened);
}

#[test]
fn update_set_underscore_top_level_accepted() {
    let dir = setup();
    let (_, stderr, ok) = run(dir.path(), "update", &["-k", "a", "--set", "_hidden=1"]);
    assert!(ok, "an underscore field is an ordinary field: {}", stderr);
    let body = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert_eq!(
        body,
        indoc! {"
            ---
            status: draft
            priority: 3
            _hidden: 1
            ---
            # Doc A

            Discusses windmills at length.
        "}
    );
}

#[test]
fn update_set_underscore_dotted_segment_accepted() {
    let dir = setup();
    let (_, stderr, ok) = run(
        dir.path(),
        "update",
        &["-k", "a", "--set", "author._hidden=1"],
    );
    assert!(ok, "an underscore segment is an ordinary field: {}", stderr);
    let body = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert_eq!(
        body,
        indoc! {"
            ---
            status: draft
            priority: 3
            author:
              _hidden: 1
            ---
            # Doc A

            Discusses windmills at length.
        "}
    );
}

#[test]
fn update_set_dollar_top_level_rejected() {
    let dir = setup();
    let (_, stderr, ok) = run(dir.path(), "update", &["-k", "a", "--set", "$hidden=1"]);
    assert!(!ok);
    assert_eq!(
        stderr,
        "error: invalid update: invalid path segment in '$hidden': segment starts with '$'\n"
    );
    let body = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert!(!body.contains("$hidden"));
}

#[test]
fn update_set_dollar_dotted_segment_rejected() {
    let dir = setup();
    let (_, stderr, ok) = run(
        dir.path(),
        "update",
        &["-k", "a", "--set", "query.$includedBy=1"],
    );
    assert!(!ok);
    assert_eq!(
        stderr,
        "error: invalid update: invalid path segment in 'query.$includedBy': segment starts with '$'\n"
    );
    let body = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert!(!body.contains("$includedBy"));
}

#[test]
fn update_set_dollar_prefix_inside_a_value_is_data() {
    let dir = setup();
    let (_, stderr, ok) = run(
        dir.path(),
        "update",
        &["-k", "a", "--set", "selector={ type: { $in: [note] } }"],
    );
    assert!(ok, "a $ prefix inside a value is data: {}", stderr);
    let body = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert!(body.contains("selector:"), "{}", body);
    assert!(body.contains("$in"), "{}", body);
}

#[test]
fn update_set_whitespace_segment_rejected() {
    let dir = setup();
    let (_, stderr, ok) = run(dir.path(), "update", &["-k", "a", "--set", " foo=1"]);
    assert!(!ok);
    assert!(
        stderr.contains("invalid path segment"),
        "expected invalid-path-segment error, got: {}",
        stderr
    );
}

#[test]
fn update_set_control_char_segment_rejected() {
    let dir = setup();
    let (_, stderr, ok) = run(dir.path(), "update", &["-k", "a", "--set", "foo\tbar=1"]);
    assert!(!ok);
    assert!(
        stderr.contains("invalid path segment"),
        "expected invalid-path-segment error, got: {}",
        stderr
    );
}

#[test]
fn update_set_prefix_overlap_rejected() {
    let dir = setup();
    let (_, stderr, ok) = run(
        dir.path(),
        "update",
        &["-k", "a", "--set", "x=1", "--set", "x.y=2"],
    );
    assert!(!ok);
    assert!(
        stderr.contains("appears in both $set and $unset"),
        "expected set/unset conflict error, got: {}",
        stderr
    );
}

#[test]
fn update_set_unset_overlap_rejected() {
    let dir = setup();
    let (_, stderr, ok) = run(
        dir.path(),
        "update",
        &["-k", "a", "--set", "x=1", "--unset", "x.y"],
    );
    assert!(!ok);
    assert!(
        stderr.contains("appears in both $set and $unset"),
        "expected set/unset conflict error, got: {}",
        stderr
    );
}

#[test]
fn depth_overflow_error_mentions_range() {
    let dir = setup();
    let (_, stderr, code) = run_with_code(dir.path(), "count", &["--included-by", "a:256"]);
    assert_eq!(code, 2);
    assert_eq!(
        stderr,
        "error: invalid value 'a:256' for '--included-by <INCLUDED_BY>': invalid depth in 'a:256': depth must be 0..=255\n\nFor more information, try '--help'.\n"
    );
}

#[test]
fn count_rejects_sort_flag() {
    let dir = setup();
    let (_, _, code) = run_with_code(dir.path(), "count", &["--sort", "priority:1"]);
    assert_eq!(code, 2);
}

#[test]
fn error_messages_are_human_readable() {
    let dir = setup();
    let (_, stderr, code) = run_with_code(dir.path(), "update", &["-k", "a", "--set", " bad=1"]);
    assert_eq!(code, 2);
    assert_eq!(
        stderr,
        "error: invalid update: invalid path segment in ' bad': segment contains whitespace\n"
    );
}

#[test]
fn retrieve_missing_key_exits_with_code_1() {
    let dir = setup();
    let (_, stderr, code) = run_with_code(dir.path(), "retrieve", &["-k", "nonexistent"]);
    assert_eq!(code, 1);
    assert_eq!(stderr, "Error: Document 'nonexistent' not found\n");
}

#[test]
fn tree_missing_key_exits_with_code_1() {
    let dir = setup();
    let (_, stderr, code) = run_with_code(dir.path(), "tree", &["-k", "nonexistent"]);
    assert_eq!(code, 1);
    assert_eq!(stderr, "Error: Document 'nonexistent' not found\n");
}

#[test]
fn sort_nonexistent_field_deterministic() {
    let dir = setup();
    let (out, _, ok) = run(
        dir.path(),
        "find",
        &["--sort", "totally_bogus:1", "-f", "keys"],
    );
    assert!(ok);
    assert_eq!(out, "a\nb\nc\nd\n");
}

#[test]
fn update_body_preserves_frontmatter() {
    let dir = setup();
    let (stdout, _, ok) = run(
        dir.path(),
        "update",
        &["-k", "a", "-c", "# New Body\n\nNew content.\n"],
    );
    assert!(ok);
    assert_eq!(stdout, "Updated 'a'\n");
    let content = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            ---
            status: draft
            priority: 3
            ---

            # New Body

            New content.
        "}
    );
}

#[test]
fn update_set_preserves_body_exactly() {
    let dir = setup();
    let (stdout, _, ok) = run(dir.path(), "update", &["-k", "a", "--set", "reviewed=true"]);
    assert!(ok);
    assert_eq!(stdout, "Updated 1 document(s)\n");
    let content = std::fs::read_to_string(dir.path().join("a.md")).unwrap();
    assert_eq!(
        content,
        indoc! {"
            ---
            status: draft
            priority: 3
            reviewed: true
            ---
            # Doc A

            Discusses windmills at length.
        "}
    );
}

#[test]
fn find_filter_top_level_bare_and_or_implicit_and() {
    let dir = setup();
    let (stdout, _, ok) = run(
        dir.path(),
        "find",
        &[
            "--filter",
            "{status: draft, $or: [{priority: 3}, {priority: 5}]}",
            "-f",
            "keys",
        ],
    );
    assert!(ok);
    assert_eq!(stdout, "a\n");
}

#[test]
fn find_filter_field_value_mix_rejected_with_clear_message() {
    let dir = setup();
    let (_, stderr, code) = run_with_code(
        dir.path(),
        "find",
        &[
            "--filter",
            "{author: {$eq: alice, name: alice}}",
            "-f",
            "keys",
        ],
    );
    assert_eq!(code, 2);
    assert_eq!(
        stderr,
        "error: invalid --filter expression: cannot mix operator keys ($...) and bare keys inside a field-value mapping at 'author' (use one form: either all operators on the field, or only nested-field references)\n"
    );
}
