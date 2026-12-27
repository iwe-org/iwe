use diwe::config::{Configuration, MarkdownOptions, SearchOptions, WorkspaceOptions};
use indoc::indoc;
use std::fs::{create_dir_all, write};
use std::process::Command;
use tempfile::TempDir;

fn setup_workspace() -> TempDir {
    setup_workspace_with_search_language("english")
}

fn setup_workspace_with_search_language(language: &str) -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let temp_path = temp_dir.path();

    create_dir_all(temp_path.join(".iwe")).expect("Failed to create .iwe directory");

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
        search: SearchOptions {
            language: language.to_string(),
        },
        ..Default::default()
    };

    let config_content = toml::to_string(&config).expect("Failed to serialize config to TOML");
    write(temp_path.join(".iwe").join("config.toml"), config_content)
        .expect("Should write config file");

    temp_dir
}

fn run_iwe(dir: &std::path::Path, args: &[&str]) -> (String, String, bool) {
    let mut command = Command::new(crate::common::get_iwe_binary_path());
    command.arg("find").current_dir(dir);

    for arg in args {
        command.arg(arg);
    }

    let output = command.output().expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let success = output.status.success();

    (stdout, stderr, success)
}

#[test]
fn test_find_lists_all_documents() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Document One

            Content one.
        "},
    )
    .unwrap();

    write(
        dir.path().join("doc2.md"),
        indoc! {"
            # Document Two

            Content two.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "title": "Document One",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          },
          {
            "key": "doc2",
            "title": "Document Two",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_yaml_format() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Document One

            Content one.
        "},
    )
    .unwrap();

    write(
        dir.path().join("doc2.md"),
        indoc! {"
            # Document Two

            Content two.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "yaml"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - key: doc1
          title: Document One
          references: []
          includes: []
          referencedBy: []
          includedBy: []
        - key: doc2
          title: Document Two
          references: []
          includes: []
          referencedBy: []
          includedBy: []
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_lexical_matches_title_and_body() {
    let dir = setup_workspace();

    write(
        dir.path().join("authentication.md"),
        "# User Authentication\n\nAuth content.",
    )
    .unwrap();
    write(
        dir.path().join("database.md"),
        "# Database Config\n\nDB content.",
    )
    .unwrap();
    write(dir.path().join("api.md"), "# API Endpoints\n\nAPI content.").unwrap();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--lexical", "authentication", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "authentication",
            "title": "User Authentication",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_lexical_ranks_by_body_term() {
    let dir = setup_workspace();

    write(
        dir.path().join("first.md"),
        "# First Note\n\nThe migration guide explains postgres in detail.",
    )
    .unwrap();
    write(
        dir.path().join("second.md"),
        "# Second Note\n\nA general overview of the project.",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--lexical", "postgres", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "first\n");
}

#[test]
fn test_find_lexical_matches_inflected_form_in_non_latin_script() {
    let dir = setup_workspace_with_search_language("russian");

    write(
        dir.path().join("first.md"),
        "# First Note\n\nНовые книги лежат на столе.",
    )
    .unwrap();
    write(
        dir.path().join("second.md"),
        "# Second Note\n\nA general overview of the project.",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--lexical", "книгой", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "first\n");
}

#[test]
fn test_find_lexical_matches_word_inside_cjk_text() {
    let dir = setup_workspace();

    write(
        dir.path().join("first.md"),
        "# First Note\n\n院子里有一棵苹果树。",
    )
    .unwrap();
    write(
        dir.path().join("second.md"),
        "# Second Note\n\n和平的国家。",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--lexical", "苹果", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "first\n");
}

#[test]
fn test_find_lexical_matches_single_character_inside_cjk_text() {
    let dir = setup_workspace();

    write(
        dir.path().join("first.md"),
        "# First Note\n\n这里有一只猫在睡觉。",
    )
    .unwrap();
    write(
        dir.path().join("second.md"),
        "# Second Note\n\n今天天气很好。",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--lexical", "猫", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "first\n");
}

#[test]
fn test_find_positional_is_fuzzy_and_warns() {
    let dir = setup_workspace();

    write(
        dir.path().join("authentication.md"),
        "# User Authentication\n\nAuth content.",
    )
    .unwrap();
    write(
        dir.path().join("database.md"),
        "# Database Config\n\nDB content.",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["authentication", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "authentication\n");
    assert_eq!(
        stderr,
        "warning: the bare `find <query>` form is deprecated and defaults to fuzzy matching; it will be removed. Use `find --fuzzy <query>` or `find --lexical <query>`.\n"
    );
}

#[test]
fn test_find_fuzzy_matches_partial_lexical_does_not() {
    let dir = setup_workspace();

    write(
        dir.path().join("authentication.md"),
        "# Authentication\n\nLogin flow.",
    )
    .unwrap();
    write(dir.path().join("storage.md"), "# Storage\n\nDisk notes.").unwrap();

    let (fuzzy_out, stderr, success) = run_iwe(dir.path(), &["--fuzzy", "auth", "-f", "keys"]);
    assert!(success, "stderr: {}", stderr);
    assert_eq!(fuzzy_out, "authentication\n");

    let (lexical_out, stderr, success) = run_iwe(dir.path(), &["--lexical", "auth", "-f", "keys"]);
    assert!(success, "stderr: {}", stderr);
    assert_eq!(lexical_out, "");
}

#[test]
fn test_find_fuzzy_ignores_case_like_lexical() {
    let dir = setup_workspace();

    write(dir.path().join("plan.md"), "# project plan\n\nText.").unwrap();
    write(dir.path().join("storage.md"), "# storage\n\nDisk notes.").unwrap();

    let (fuzzy_out, stderr, success) = run_iwe(dir.path(), &["--fuzzy", "Project", "-f", "keys"]);
    assert!(success, "stderr: {}", stderr);
    assert_eq!(fuzzy_out, "plan\n");

    let (lexical_out, stderr, success) =
        run_iwe(dir.path(), &["--lexical", "Project", "-f", "keys"]);
    assert!(success, "stderr: {}", stderr);
    assert_eq!(lexical_out, "plan\n");
}

#[test]
fn test_find_lexical_all_stopwords_warns() {
    let dir = setup_workspace();

    write(
        dir.path().join("document.md"),
        "# My Document\n\nThe content is here.",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--lexical", "the", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "");
    assert_eq!(
        stderr,
        "warning: --lexical query 'the' has no searchable terms after stop-word removal and stemming; it matches nothing. Try --fuzzy for common or partial words.\n"
    );
}

#[test]
fn test_find_fuzzy_and_lexical_conflict() {
    let dir = setup_workspace();

    write(dir.path().join("doc.md"), "# Doc\n\nContent.").unwrap();

    let (_, _, success) = run_iwe(dir.path(), &["term", "--fuzzy", "term", "-f", "keys"]);
    assert!(!success);
}

#[test]
fn test_find_fuzzy_lexical_fusion_ranks_both_signals_first() {
    let dir = setup_workspace();

    write(dir.path().join("signal.md"), "# signal\n\nBody.").unwrap();
    write(
        dir.path().join("report.md"),
        "# signal report\n\nsignal signal signal signal",
    )
    .unwrap();
    write(
        dir.path().join("topic.md"),
        "# unrelated topic\n\nsignal signal signal signal signal signal",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--fuzzy", "signal", "--lexical", "signal", "-f", "keys"],
    );

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "report\nsignal\ntopic\n");
}

#[test]
fn test_find_refs_to() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            [target](target)
        "},
    )
    .unwrap();

    write(
        dir.path().join("doc2.md"),
        indoc! {"
            # Doc Two

            [target](target)
        "},
    )
    .unwrap();

    write(dir.path().join("doc3.md"), "# Doc Three\n\nNo refs.").unwrap();
    write(dir.path().join("target.md"), "# Target\n\nTarget content.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--refs-to", "target", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "title": "Doc One",
            "references": [],
            "includes": [
              {
                "key": "target",
                "title": "Target",
                "sectionPath": []
              }
            ],
            "referencedBy": [],
            "includedBy": []
          },
          {
            "key": "doc2",
            "title": "Doc Two",
            "references": [],
            "includes": [
              {
                "key": "target",
                "title": "Target",
                "sectionPath": []
              }
            ],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_refs_from() {
    let dir = setup_workspace();

    write(
        dir.path().join("source.md"),
        indoc! {"
            # Source

            [child1](child1)

            [child2](child2)
        "},
    )
    .unwrap();

    write(dir.path().join("child1.md"), "# Child One\n\nContent.").unwrap();
    write(dir.path().join("child2.md"), "# Child Two\n\nContent.").unwrap();
    write(
        dir.path().join("other.md"),
        "# Other\n\nNot referenced by source.",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--refs-from", "source", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "child1",
            "title": "Child One",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [
              {
                "key": "source",
                "title": "Source",
                "sectionPath": []
              }
            ]
          },
          {
            "key": "child2",
            "title": "Child Two",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [
              {
                "key": "source",
                "title": "Source",
                "sectionPath": []
              }
            ]
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_limit() {
    let dir = setup_workspace();

    for i in 1..=10 {
        write(
            dir.path().join(format!("doc{}.md", i)),
            format!("# Document {}\n\nContent.", i),
        )
        .unwrap();
    }

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--limit", "3", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "title": "Document 1",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          },
          {
            "key": "doc10",
            "title": "Document 10",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          },
          {
            "key": "doc2",
            "title": "Document 2",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_limit_in_markdown() {
    let dir = setup_workspace();

    write(dir.path().join("a.md"), "# A\n\nA body.").unwrap();
    write(dir.path().join("b.md"), "# B\n\nB body.").unwrap();
    write(dir.path().join("c.md"), "# C\n\nC body.").unwrap();
    write(dir.path().join("d.md"), "# D\n\nD body.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--limit", "2", "-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [A](a)
        - [B](b)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_keys_format() {
    let dir = setup_workspace();

    write(dir.path().join("alpha.md"), "# Alpha\n\nContent.").unwrap();
    write(dir.path().join("beta.md"), "# Beta\n\nContent.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "keys"]);

    assert!(success, "stderr: {}", stderr);

    let keys: Vec<&str> = stdout.lines().collect();
    assert!(keys.contains(&"alpha"));
    assert!(keys.contains(&"beta"));
}

#[test]
fn test_find_keys_format_with_projection() {
    let dir = setup_workspace();

    write(dir.path().join("alpha.md"), "# Alpha\n\nContent.").unwrap();
    write(dir.path().join("beta.md"), "# Beta\n\nContent.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "keys", "--project", "title"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "alpha\nbeta\n");
}

#[test]
fn test_find_markdown_format() {
    let dir = setup_workspace();

    write(
        dir.path().join("test-doc.md"),
        "# Test Document\n\nContent.",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    assert_eq!(
        stdout,
        indoc! {"
            - [Test Document](test-doc)
        "}
    );
}

#[test]
fn test_find_with_parent_documents() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            ## Section One

            [child](child)
        "},
    )
    .unwrap();

    write(dir.path().join("child.md"), "# Child\n\nChild content.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "child",
            "title": "Child",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [
              {
                "key": "parent",
                "title": "Parent",
                "sectionPath": [
                  "Section One"
                ]
              }
            ]
          },
          {
            "key": "parent",
            "title": "Parent",
            "references": [],
            "includes": [
              {
                "key": "child",
                "title": "Child",
                "sectionPath": [
                  "Section One"
                ]
              }
            ],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_is_root_flag() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            [child](child)
        "},
    )
    .unwrap();

    write(dir.path().join("child.md"), "# Child\n\nChild content.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "child",
            "title": "Child",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [
              {
                "key": "parent",
                "title": "Parent",
                "sectionPath": []
              }
            ]
          },
          {
            "key": "parent",
            "title": "Parent",
            "references": [],
            "includes": [
              {
                "key": "child",
                "title": "Child",
                "sectionPath": []
              }
            ],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_incoming_outgoing_refs() {
    let dir = setup_workspace();

    write(
        dir.path().join("hub.md"),
        indoc! {"
            # Hub

            [child1](child1)

            [child2](child2)
        "},
    )
    .unwrap();

    write(
        dir.path().join("referrer.md"),
        indoc! {"
            # Referrer

            Check out [hub](hub) for more.
        "},
    )
    .unwrap();

    write(dir.path().join("child1.md"), "# Child One\n\nContent.").unwrap();
    write(dir.path().join("child2.md"), "# Child Two\n\nContent.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "child1",
            "title": "Child One",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [
              {
                "key": "hub",
                "title": "Hub",
                "sectionPath": []
              }
            ]
          },
          {
            "key": "child2",
            "title": "Child Two",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [
              {
                "key": "hub",
                "title": "Hub",
                "sectionPath": []
              }
            ]
          },
          {
            "key": "hub",
            "title": "Hub",
            "references": [],
            "includes": [
              {
                "key": "child1",
                "title": "Child One",
                "sectionPath": []
              },
              {
                "key": "child2",
                "title": "Child Two",
                "sectionPath": []
              }
            ],
            "referencedBy": [
              {
                "key": "referrer",
                "title": "Referrer",
                "sectionPath": []
              }
            ],
            "includedBy": []
          },
          {
            "key": "referrer",
            "title": "Referrer",
            "references": [
              {
                "key": "hub",
                "title": "Hub",
                "sectionPath": []
              }
            ],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_empty_workspace() {
    let dir = setup_workspace();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        []
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_query_with_no_match() {
    let dir = setup_workspace();

    write(dir.path().join("document.md"), "# My Document\n\nContent.").unwrap();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--fuzzy", "zzzznonexistent", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        []
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_search_query_in_output() {
    let dir = setup_workspace();

    write(dir.path().join("test.md"), "# Test\n\nContent.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--fuzzy", "myquery", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        []
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_no_query_null_in_output() {
    let dir = setup_workspace();

    write(dir.path().join("test.md"), "# Test\n\nContent.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "test",
            "title": "Test",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_markdown_with_query() {
    let dir = setup_workspace();

    write(dir.path().join("match.md"), "# Match\n\nMatching content.").unwrap();
    write(dir.path().join("other.md"), "# Other\n\nOther content.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--fuzzy", "match", "-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [Match](match)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_refs_to_inline_link() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            See [target](target) for details.
        "},
    )
    .unwrap();

    write(dir.path().join("target.md"), "# Target\n\nTarget content.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--refs-to", "target", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "title": "Doc One",
            "references": [
              {
                "key": "target",
                "title": "Target",
                "sectionPath": []
              }
            ],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_markdown_multi_doc_stream() {
    let dir = setup_workspace();

    write(dir.path().join("alpha.md"), "# Alpha\n\nAlpha body.").unwrap();
    write(dir.path().join("beta.md"), "# Beta\n\nBeta body.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [Alpha](alpha)
        - [Beta](beta)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_markdown_includes_parent_edges() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            [child](child)
        "},
    )
    .unwrap();

    write(dir.path().join("child.md"), "# Child\n\nChild body.").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "markdown", "-k", "child"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [Child](child) <- [Parent](parent)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_markdown_empty_results() {
    let dir = setup_workspace();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "");
}

#[test]
fn test_find_project_replace_drops_defaults() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            status: draft
            priority: 5
            ---
            # Doc One
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--project", "key=$key,status,priority", "-f", "json"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "status": "draft",
            "priority": 5
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_pseudo_content() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            Hello.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--project", "k=$key,body=$content", "-f", "json"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "k": "doc1",
            "body": "# Doc One\n\nHello.\n"
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_bare_pseudo_uses_default_name() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--project", "$content", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "content": "# Doc One\n\nBody.\n"
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_yaml_mapping_form() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            status: draft
            ---
            # Doc One
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--project", "{key: $key, status: 1}", "-f", "json"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "status": "draft"
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_add_fields_extends_default() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            status: draft
            ---
            # Doc One

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--add-fields", "body=$content", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "key": "doc1",
            "title": "Doc One",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [],
            "body": "# Doc One\n\nBody.\n",
            "status": "draft"
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_and_add_fields_conflict() {
    let dir = setup_workspace();
    write(dir.path().join("a.md"), "# A").unwrap();

    let (_stdout, stderr, success) =
        run_iwe(dir.path(), &["--project", "key", "--add-fields", "status"]);

    assert!(!success, "stderr: {}", stderr);
    assert!(
        stderr.contains("cannot be used with"),
        "expected conflict error, got: {}",
        stderr
    );
}

#[test]
fn test_find_project_unknown_pseudo_rejected() {
    let dir = setup_workspace();
    write(dir.path().join("a.md"), "# A").unwrap();

    let (_stdout, stderr, success) = run_iwe(dir.path(), &["--project", "$bogus"]);

    assert!(!success, "stderr: {}", stderr);
    assert!(
        stderr.contains("unknown projection source") || stderr.contains("$bogus"),
        "stderr: {}",
        stderr
    );
}

#[test]
fn test_find_project_frontmatter_fields_render_as_annotations() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            status: draft
            priority: 5
            ---
            # Doc One
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--project", "status,priority", "-f", "markdown"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [doc1](doc1) · status: draft · priority: 5
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_content_renders_body_only() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--project", "body=$content", "-f", "markdown"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        ````markdown #doc1
        # Doc One

        Body.
        ````
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_key_only_renders_link() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--project", "key", "-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [doc1](doc1)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_missing_frontmatter_field_emits_null() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--project", "pillar", "-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [doc1](doc1) · pillar: null
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_default_projection_omits_empty_edges() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [Doc One](doc1)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_default_projection_renders_inclusion_edges() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            [Doc One](doc1)
        "},
    )
    .unwrap();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--key", "doc1", "-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [Doc One](doc1) <- [Parent](parent)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_index_line_with_scalar_annotation() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            [Doc One](doc1)
        "},
    )
    .unwrap();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            status: review
            ---
            # Doc One

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--key", "doc1", "--add-fields", "status", "-f", "markdown"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [Doc One](doc1) <- [Parent](parent) · status: review
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_index_line_with_outgoing_edge() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            [Child](child)
        "},
    )
    .unwrap();

    write(
        dir.path().join("child.md"),
        indoc! {"
            # Child

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--key", "parent", "-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [Parent](parent) -> [Child](child)
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_yaml_form() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            status: draft
            ---
            # Doc One
        "},
    )
    .unwrap();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--project", "k=$key,status", "-f", "yaml"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - k: doc1
          status: draft
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_default_projection_user_fm_title_wins() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            title: FM Title
            ---
            # Heading Title

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "title": "FM Title",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_add_fields_user_fm_title_wins() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            title: FM Title
            ---
            # Heading Title

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--add-fields", "note=$key", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "title": "FM Title",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [],
            "note": "doc1"
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_empty_result_json_is_open_close_bracket_with_newline() {
    let dir = setup_workspace();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "[]\n");
}

#[test]
fn test_find_empty_result_yaml_is_empty_sequence() {
    let dir = setup_workspace();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "yaml"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "[]\n");
}

#[test]
fn test_find_json_output_ends_with_single_newline() {
    let dir = setup_workspace();

    write(dir.path().join("a.md"), "# A\n").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);
    assert!(stdout.ends_with("]\n"), "stdout: {:?}", stdout);
    assert!(!stdout.ends_with("]\n\n"), "stdout: {:?}", stdout);
}

#[test]
fn test_find_yaml_output_no_trailing_double_newline() {
    let dir = setup_workspace();

    write(dir.path().join("a.md"), "# A\n").unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "yaml"]);

    assert!(success, "stderr: {}", stderr);
    assert!(!stdout.ends_with("\n\n"), "stdout: {:?}", stdout);
}

#[test]
fn test_find_project_renamed_edge_renders_inline() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            [Child](child)
        "},
    )
    .unwrap();

    write(
        dir.path().join("child.md"),
        indoc! {"
            # Child
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &[
            "--key",
            "child",
            "--project",
            "parents=$includedBy",
            "-f",
            "markdown",
        ],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - [child](child) · parents: [{key: parent, title: Parent, sectionPath: []}]
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_field_order_preserved_json() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Heading

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--project", "z=$key,a=$title,m=$content", "-f", "json"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "z": "doc1",
            "a": "Heading",
            "m": "# Heading\n\nBody.\n"
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_field_order_preserved_yaml() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Heading

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--project", "z=$key,a=$title,m=$content", "-f", "yaml"],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {"
        - z: doc1
          a: Heading
          m: |
            # Heading

            Body.
    "};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_project_includes_edges_json_shape() {
    let dir = setup_workspace();

    write(
        dir.path().join("parent.md"),
        indoc! {"
            # Parent

            [Child](child)
        "},
    )
    .unwrap();

    write(
        dir.path().join("child.md"),
        indoc! {"
            # Child
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &[
            "--key",
            "parent",
            "--project",
            "k=$key,inc=$includes",
            "-f",
            "json",
        ],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "k": "parent",
            "inc": [
              {
                "key": "child",
                "title": "Child",
                "sectionPath": []
              }
            ]
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_add_fields_collision_overwrites_default_title() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Heading Title

            Body.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--add-fields", "title=$key", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "doc1",
            "title": "doc1",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_default_projection_user_fm_key_wins() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            key: user-supplied
            ---
            # Heading
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r#"
        [
          {
            "key": "user-supplied",
            "title": "Heading",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": []
          }
        ]
    "#};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_roots_flag() {
    let dir = setup_workspace();

    write(
        dir.path().join("root.md"),
        indoc! {"
            # Root

            [Child](child)
        "},
    )
    .unwrap();

    write(
        dir.path().join("child.md"),
        indoc! {"
            # Child

            Content.
        "},
    )
    .unwrap();

    write(
        dir.path().join("standalone.md"),
        indoc! {"
            # Standalone

            No links.
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--roots", "-f", "keys"]);
    assert!(success);
    assert_eq!(stdout, "root\nstandalone\n");
    assert_eq!(
        stderr,
        "warning: --roots is deprecated; use --filter '$includedBy: { $size: 0 }'\n"
    );
}

#[test]
fn test_find_roots_combined_with_filter() {
    let dir = setup_workspace();

    write(
        dir.path().join("root-a.md"),
        indoc! {"
            ---
            status: draft
            ---
            # Root A

            [Child](child)
        "},
    )
    .unwrap();

    write(
        dir.path().join("root-b.md"),
        indoc! {"
            ---
            status: published
            ---
            # Root B

            Content.
        "},
    )
    .unwrap();

    write(
        dir.path().join("child.md"),
        indoc! {"
            ---
            status: draft
            ---
            # Child

            Content.
        "},
    )
    .unwrap();

    let (stdout, _, success) = run_iwe(
        dir.path(),
        &["--roots", "--filter", "status: draft", "-f", "keys"],
    );
    assert!(success);
    assert_eq!(stdout, "root-a\n");
}

#[test]
fn test_find_max_document_tokens_truncates_content_field() {
    let dir = setup_workspace();

    write(
        dir.path().join("apple.md"),
        "# Apple\n\nred green yellow orange purple\n",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &[
            "--lexical",
            "apple",
            "--project",
            "body=$content",
            "--max-document-tokens",
            "3",
            "-f",
            "json",
        ],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "body": "# Apple\n\n\n\n⋯ truncated (6 tokens omitted)"
          }
        ]
    "##};

    assert_eq!(stdout, expected);
    assert_eq!(
        stderr,
        "warning: output truncated — returned 1/1 documents, 1 clipped to --max-document-tokens; ~11 tokens. Narrow with --filter or raise --max-document-tokens.\n"
    );
}

#[test]
fn test_find_max_tokens_drops_rows() {
    let dir = setup_workspace();

    write(
        dir.path().join("apple.md"),
        "# Apple\n\nred green yellow orange purple\n",
    )
    .unwrap();
    write(
        dir.path().join("berry.md"),
        "# Berry\n\nsweet tart juicy ripe fresh\n",
    )
    .unwrap();
    write(
        dir.path().join("cherry.md"),
        "# Cherry\n\ndark bright bold rich deep\n",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &[
            "--project",
            "body=$content",
            "--max-tokens",
            "12",
            "-f",
            "keys",
        ],
    );

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "apple\n");
    assert_eq!(
        stderr,
        "warning: output truncated — returned 1/3 documents; ~9 tokens (budget 12). Narrow with --filter or raise --limit/--max-tokens.\n"
    );
}

#[test]
fn test_find_metadata_index_ignores_token_budgets() {
    let dir = setup_workspace();

    write(
        dir.path().join("apple.md"),
        "# Apple\n\nred green yellow orange purple\n",
    )
    .unwrap();
    write(
        dir.path().join("berry.md"),
        "# Berry\n\nsweet tart juicy ripe fresh\n",
    )
    .unwrap();
    write(
        dir.path().join("cherry.md"),
        "# Cherry\n\ndark bright bold rich deep\n",
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "keys", "--max-tokens", "1"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "apple\nberry\ncherry\n");
    assert_eq!(stderr, "");
}

#[test]
fn test_find_blocks_flag_locates_blocks() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            alpha TODO beta
        "},
    )
    .unwrap();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--blocks", "{ $text: TODO }", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "key": "doc1",
            "title": "Doc One",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [],
            "blocks": [
              {
                "type": "paragraph",
                "path": [],
                "text": "alpha TODO beta"
              }
            ]
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_matches_flag_filters_membership_and_greps() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            alpha TODO beta
        "},
    )
    .unwrap();
    write(
        dir.path().join("doc2.md"),
        indoc! {"
            # Doc Two

            nothing here
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--matches", "TODO", "-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "key": "doc1",
            "title": "Doc One",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [],
            "matches": [
              {
                "path": [],
                "text": "alpha TODO beta"
              }
            ]
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_matches_flag_markdown_grep_lines() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            alpha TODO beta
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["--matches", "TODO", "-f", "markdown"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "- [Doc One](doc1)\ndoc1 › alpha TODO beta\n");
}

#[test]
fn test_find_content_filter_membership() {
    let dir = setup_workspace();

    write(
        dir.path().join("doc1.md"),
        indoc! {"
            # Doc One

            ## Status

            active
        "},
    )
    .unwrap();
    write(
        dir.path().join("doc2.md"),
        indoc! {"
            # Doc Two

            no section here
        "},
    )
    .unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--filter", "$content: { $header: Status }", "-f", "keys"],
    );

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "doc1\n");
}

fn setup_prefixed_frontmatter() -> TempDir {
    let dir = setup_workspace();
    write(
        dir.path().join("doc1.md"),
        indoc! {"
            ---
            kind: hub
            \"$foo\": 1
            _private: 1
            query:
              filter:
                kind: { $exists: true }
                $includedBy: { $size: 0 }
            ---
            # Doc One
        "},
    )
    .unwrap();
    dir
}

#[test]
fn test_find_json_shows_prefixed_frontmatter_fields() {
    let dir = setup_prefixed_frontmatter();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-f", "json"]);

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "key": "doc1",
            "title": "Doc One",
            "references": [],
            "includes": [],
            "referencedBy": [],
            "includedBy": [],
            "kind": "hub",
            "$foo": 1,
            "_private": 1,
            "query": {
              "filter": {
                "kind": {
                  "$exists": true
                },
                "$includedBy": {
                  "$size": 0
                }
              }
            }
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_underscore_field_filters_sorts_and_projects() {
    let dir = setup_prefixed_frontmatter();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &[
            "--filter",
            "{ _private: 1 }",
            "--sort",
            "_private:1",
            "--project",
            "_private",
            "-f",
            "json",
        ],
    );

    assert!(success, "stderr: {}", stderr);

    let expected = indoc! {r##"
        [
          {
            "_private": 1
          }
        ]
    "##};

    assert_eq!(stdout, expected);
}

#[test]
fn test_find_dollar_segment_in_filter_rejected() {
    let dir = setup_prefixed_frontmatter();

    let (_stdout, stderr, success) =
        run_iwe(dir.path(), &["--filter", "{ query.filter.$includedBy: 1 }"]);

    assert!(!success);
    assert_eq!(
        stderr,
        "error: invalid --filter expression: invalid path segment in 'query.filter.$includedBy': segment starts with '$'\n"
    );
}

#[test]
fn test_find_dollar_segment_in_sort_rejected() {
    let dir = setup_prefixed_frontmatter();

    let (_stdout, stderr, success) = run_iwe(dir.path(), &["--sort", "query.filter.$includedBy:1"]);

    assert!(!success);
    assert_eq!(
        stderr,
        "error: invalid path segment in 'query.filter.$includedBy': segment starts with '$'\n"
    );
}

#[test]
fn test_find_dollar_segment_in_projection_rejected() {
    let dir = setup_prefixed_frontmatter();

    let (_stdout, stderr, success) =
        run_iwe(dir.path(), &["--project", "x=query.filter.$includedBy"]);

    assert!(!success);
    assert_eq!(
        stderr,
        "error: invalid value 'x=query.filter.$includedBy' for '--project <PROJECT>': invalid path segment in 'query.filter.$includedBy': segment starts with '$'\n\nFor more information, try '--help'.\n"
    );
}

fn setup_named_documents() -> TempDir {
    let dir = setup_workspace();
    for (file, name) in [("a.md", "apple"), ("b.md", "Zebra"), ("c.md", "Émile")] {
        write(
            dir.path().join(file),
            format!("---\nname: {}\n---\n# {}\n", name, name),
        )
        .unwrap();
    }
    dir
}

fn names_in_output(stdout: &str) -> Vec<String> {
    let docs: Vec<serde_json::Value> = serde_json::from_str(stdout).expect("json output");
    docs.iter()
        .map(|doc| doc["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn test_find_sort_uses_workspace_locale_by_default() {
    let dir = setup_named_documents();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--sort", "name:1", "--project", "name", "-f", "json"],
    );

    assert!(success, "stderr: {}", stderr);
    assert_eq!(names_in_output(&stdout), vec!["apple", "Émile", "Zebra"]);
}

#[test]
fn test_find_sort_binary_collation() {
    let dir = setup_named_documents();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--sort", "name:1:binary", "--project", "name", "-f", "json"],
    );

    assert!(success, "stderr: {}", stderr);
    assert_eq!(names_in_output(&stdout), vec!["Zebra", "apple", "Émile"]);
}

#[test]
fn test_find_sort_locale_collation_descending() {
    let dir = setup_named_documents();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &["--sort", "name:-1:sv-SE", "--project", "name", "-f", "json"],
    );

    assert!(success, "stderr: {}", stderr);
    assert_eq!(names_in_output(&stdout), vec!["Zebra", "Émile", "apple"]);
}

#[test]
fn test_find_sort_rejects_unknown_collation() {
    let dir = setup_named_documents();

    let (_stdout, stderr, success) = run_iwe(dir.path(), &["--sort", "name:1:natural"]);

    assert!(!success);
    assert_eq!(
        stderr,
        "error: invalid sort collation 'natural': expected 'binary' or a BCP-47 locale tag such as 'sv-SE'\n"
    );
}

#[test]
fn test_find_sort_rejects_bad_direction() {
    let dir = setup_named_documents();

    for value in ["name:asc", "name:2", "name:asc:binary"] {
        let (_stdout, stderr, success) = run_iwe(dir.path(), &["--sort", value]);
        assert!(!success);
        let dir_text = value.split(':').nth(1).unwrap();
        assert_eq!(
            stderr,
            format!(
                "error: invalid sort direction '{}': expected 1 or -1\n",
                dir_text
            )
        );
    }
}

#[test]
fn test_find_filter_empty_mapping_matches_only_literal_empty_mapping() {
    let temp_dir = setup_workspace();
    let temp_path = temp_dir.path();
    write(
        temp_path.join("first.md"),
        "---\nstatus: {}\n---\n\n# First\n",
    )
    .unwrap();
    write(
        temp_path.join("second.md"),
        "---\nstatus: draft\n---\n\n# Second\n",
    )
    .unwrap();
    write(temp_path.join("third.md"), "# Third\n").unwrap();

    let (stdout, stderr, success) =
        run_iwe(temp_path, &["--filter", "status: {}", "--format", "keys"]);
    assert!(success, "{}", stderr);
    assert_eq!(stdout, "first\n");
}

fn setup_extension_key_workspace() -> TempDir {
    let dir = setup_workspace();
    write(dir.path().join("page.md"), "# Page\n").unwrap();
    write(dir.path().join("page.md.md"), "# Other\n\n[Child](child)\n").unwrap();
    write(dir.path().join("child.md"), "# Child\n").unwrap();
    dir
}

#[test]
fn test_find_key_flag_selects_a_key_that_keeps_its_extension() {
    let dir = setup_extension_key_workspace();

    let (stdout, stderr, success) = run_iwe(dir.path(), &["-k", "page.md", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "page.md\n");
}

#[test]
fn test_find_filter_key_selects_a_key_that_keeps_its_extension() {
    let dir = setup_extension_key_workspace();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--filter", "$key: page.md", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "page.md\n");
}

#[test]
fn test_find_included_by_resolves_a_key_that_keeps_its_extension() {
    let dir = setup_extension_key_workspace();

    let (stdout, stderr, success) =
        run_iwe(dir.path(), &["--included-by", "page.md", "-f", "keys"]);

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "child\n");
}

#[test]
fn markdown_index_names_a_document_once_when_several_sections_link_to_it() {
    let dir = setup_workspace();
    write(
        dir.path().join("index.md"),
        "# Index\n\n## Open\n\n- See [Task](task)\n\n## Done\n\n- See [Task](task)\n",
    )
    .unwrap();
    write(dir.path().join("task.md"), "# Task\n").unwrap();

    let (stdout, stderr, success) = run_iwe(
        dir.path(),
        &[
            "-k",
            "task",
            "--project",
            "title=$title,referencedBy=$referencedBy",
        ],
    );

    assert!(success, "stderr: {}", stderr);
    assert_eq!(stdout, "- [Task](task) <- [Index](index)\n");
}
