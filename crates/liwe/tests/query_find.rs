use crate::queries::{and, eq, exists, filter, find, gte, or};
use indoc::indoc;
use liwe::collation::TitleCollator;
use liwe::graph::Graph;
use liwe::model::config::MarkdownOptions;
use liwe::query::{
    Collation, Filter, FindOp, Outcome, Projection, ProjectionBase, ProjectionField,
    ProjectionSource, PseudoField, Sort,
};
use liwe::query::{OperationKind, execute, parse_operation};
use liwe::state::from_indoc;
use serde_yaml::{Mapping, Value};

fn run_find(docs: &str, op: FindOp) -> Vec<(String, Mapping)> {
    let graph = Graph::import(&from_indoc(docs), MarkdownOptions::default(), None);
    run_find_in(&graph, op)
}

fn run_find_in(graph: &Graph, op: FindOp) -> Vec<(String, Mapping)> {
    match execute(&find(op), graph).expect("query succeeds") {
        Outcome::Find { matches, .. } => matches
            .into_iter()
            .map(|m| (m.key.to_string(), m.document))
            .collect(),
        other => panic!("expected Find, got {:?}", other),
    }
}

fn assert_keys(docs: &str, op: FindOp, expected: &[&str]) {
    let actual: Vec<String> = run_find(docs, op).into_iter().map(|(k, _)| k).collect();
    let expected: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    assert_eq!(actual, expected);
}

#[test]
fn find_no_filter_returns_whole_corpus() {
    assert_keys(
        indoc! {"
            # A
            _
            # B
            _
            # C
        "},
        FindOp::new(),
        &["1", "2", "3"],
    );
}

#[test]
fn find_filter_status_draft() {
    assert_keys(
        indoc! {"
            ---
            status: draft
            ---
            # A
            _
            ---
            status: published
            ---
            # B
            _
            ---
            status: draft
            ---
            # C
        "},
        filter(eq("status", "draft")),
        &["1", "3"],
    );
}

#[test]
fn find_filter_with_or_and_nested() {
    assert_keys(
        indoc! {"
            ---
            modified: 2026-04-15
            priority: 9
            ---
            # A
            _
            ---
            modified: 2026-04-20
            tags:
              - urgent
            ---
            # B
            _
            ---
            modified: 2026-03-15
            priority: 9
            ---
            # C
            _
            ---
            modified: 2026-04-15
            priority: 5
            ---
            # D
        "},
        filter(and(vec![
            gte("modified", "2026-04-01"),
            or(vec![gte("priority", 8i64), eq("tags", "urgent")]),
        ])),
        &["1", "2"],
    );
}

#[test]
fn find_without_projection_emits_frontmatter_only() {
    let matches = run_find(
        indoc! {"
            ---
            status: draft
            priority: 5
            ---
            # A
        "},
        FindOp::new(),
    );
    let expected: Mapping = serde_yaml::from_str("status: draft\npriority: 5\n").expect("parses");
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].1, expected);
}

#[test]
fn find_projection_drops_unprojected_fields() {
    let matches = run_find(
        indoc! {"
            ---
            title: Foo
            author: alex
            status: draft
            ---
            # A
        "},
        filter(Filter::all()).project(Projection::fields(&["title", "status"])),
    );
    assert_eq!(matches.len(), 1);
    let doc = &matches[0].1;
    assert!(doc.contains_key(Value::String("title".into())));
    assert!(doc.contains_key(Value::String("status".into())));
    assert!(!doc.contains_key(Value::String("author".into())));
}

fn projection(fields: &[(&str, ProjectionSource)], base: ProjectionBase) -> Projection {
    Projection {
        fields: fields
            .iter()
            .map(|(name, src)| ProjectionField {
                output: (*name).to_string(),
                source: src.clone(),
            })
            .collect(),
        base,
    }
}

#[test]
fn find_projection_pseudo_key_and_title() {
    let matches = run_find(
        indoc! {"
            ---
            status: draft
            ---
            # Doc One
        "},
        filter(Filter::all()).project(projection(
            &[
                ("k", ProjectionSource::Pseudo(PseudoField::Key)),
                ("t", ProjectionSource::Pseudo(PseudoField::Title)),
            ],
            ProjectionBase::Empty,
        )),
    );
    assert_eq!(matches.len(), 1);
    let doc = &matches[0].1;
    assert_eq!(
        doc.get(Value::String("k".into())).and_then(|v| v.as_str()),
        Some("1")
    );
    assert_eq!(
        doc.get(Value::String("t".into())).and_then(|v| v.as_str()),
        Some("Doc One")
    );
    assert!(!doc.contains_key(Value::String("status".into())));
}

#[test]
fn find_projection_title_slug() {
    let matches = run_find(
        indoc! {"
            # My Cool Doc!
        "},
        filter(Filter::all()).project(projection(
            &[("slug", ProjectionSource::Pseudo(PseudoField::TitleSlug))],
            ProjectionBase::Empty,
        )),
    );
    let doc = &matches[0].1;
    assert_eq!(
        doc.get(Value::String("slug".into()))
            .and_then(|v| v.as_str()),
        Some("my-cool-doc")
    );
}

#[test]
fn find_projection_content_returns_body() {
    let matches = run_find(
        indoc! {"
            ---
            status: draft
            ---
            # Title

            Hello.
        "},
        filter(Filter::all()).project(projection(
            &[("body", ProjectionSource::Pseudo(PseudoField::Content))],
            ProjectionBase::Empty,
        )),
    );
    let doc = &matches[0].1;
    let body = doc
        .get(Value::String("body".into()))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert!(body.contains("# Title"));
    assert!(body.contains("Hello."));
    assert!(!body.contains("status"));
}

#[test]
fn find_projection_extend_keeps_defaults_and_appends() {
    let matches = run_find(
        indoc! {"
            ---
            status: draft
            ---
            # A
        "},
        filter(Filter::all()).project(projection(
            &[("body", ProjectionSource::Pseudo(PseudoField::Content))],
            ProjectionBase::Document,
        )),
    );
    let doc = &matches[0].1;
    assert!(doc.contains_key(Value::String("key".into())));
    assert!(doc.contains_key(Value::String("title".into())));
    assert!(doc.contains_key(Value::String("includedBy".into())));
    assert!(doc.contains_key(Value::String("body".into())));
    assert!(doc.contains_key(Value::String("status".into())));
}

#[test]
fn find_projection_alias_with_user_chosen_name() {
    let matches = run_find(
        indoc! {"
            # Alpha
        "},
        filter(Filter::all()).project(projection(
            &[
                ("heading", ProjectionSource::Pseudo(PseudoField::Title)),
                ("ident", ProjectionSource::Pseudo(PseudoField::Key)),
            ],
            ProjectionBase::Empty,
        )),
    );
    let doc = &matches[0].1;
    assert_eq!(
        doc.get(Value::String("heading".into()))
            .and_then(|v| v.as_str()),
        Some("Alpha")
    );
    assert!(!doc.contains_key(Value::String("title".into())));
    assert!(!doc.contains_key(Value::String("key".into())));
}

#[test]
fn find_projection_bare_identity_names_read_frontmatter() {
    let matches = run_find(
        indoc! {"
            ---
            title: Frontmatter Title
            key: frontmatter-key
            ---
            # Doc One
        "},
        filter(Filter::all()).project(Projection::fields(&["title", "key"])),
    );
    assert_eq!(matches.len(), 1);
    let mut expected = Mapping::new();
    expected.insert(
        Value::String("title".into()),
        Value::String("Frontmatter Title".into()),
    );
    expected.insert(
        Value::String("key".into()),
        Value::String("frontmatter-key".into()),
    );
    assert_eq!(matches[0].1, expected);
}

#[test]
fn find_projection_missing_frontmatter_field_is_null() {
    let matches = run_find(
        indoc! {"
            # Doc One
        "},
        filter(Filter::all()).project(Projection::fields(&["title", "key", "status"])),
    );
    assert_eq!(matches.len(), 1);
    let mut expected = Mapping::new();
    expected.insert(Value::String("title".into()), Value::Null);
    expected.insert(Value::String("key".into()), Value::Null);
    expected.insert(Value::String("status".into()), Value::Null);
    assert_eq!(matches[0].1, expected);
}

#[test]
fn find_sort_and_limit() {
    assert_keys(
        indoc! {"
            ---
            modified: 2026-04-10
            ---
            # A
            _
            ---
            modified: 2026-04-20
            ---
            # B
            _
            ---
            modified: 2026-04-15
            ---
            # C
        "},
        filter(Filter::all()).sort(Sort::desc("modified")).limit(2),
        &["2", "3"],
    );
}

fn names_sorted(names: &[&str], locale: Option<&str>, sort: Sort) -> Vec<String> {
    let docs = names
        .iter()
        .map(|name| format!("---\nname: {}\n---\n# {}\n", name, name))
        .collect::<Vec<_>>()
        .join("\n_\n");
    let mut graph = Graph::import(&from_indoc(&docs), MarkdownOptions::default(), None);
    if let Some(locale) = locale {
        graph = graph.with_collator(TitleCollator::for_locale(Some(locale)));
    }
    run_find_in(&graph, filter(Filter::all()).sort(sort))
        .into_iter()
        .map(|(key, _)| names[key.parse::<usize>().unwrap() - 1].to_string())
        .collect()
}

#[test]
fn find_sort_text_defaults_to_codepoint_order() {
    assert_eq!(
        names_sorted(
            &["apple", "Zebra", "Note 10", "Note 2", "Émile"],
            None,
            Sort::asc("name")
        ),
        vec!["Note 10", "Note 2", "Zebra", "apple", "Émile"]
    );
}

#[test]
fn find_sort_text_with_locale_ignores_case_accents_and_compares_numbers_by_value() {
    assert_eq!(
        names_sorted(
            &[
                "Zebra",
                "apple",
                "Note 10",
                "Émile",
                "Note 2",
                "Apple",
                "🚀 banana"
            ],
            Some("en"),
            Sort::asc("name")
        ),
        vec![
            "apple",
            "Apple",
            "🚀 banana",
            "Émile",
            "Note 2",
            "Note 10",
            "Zebra"
        ]
    );
}

#[test]
fn find_sort_text_with_locale_descending_reverses_natural_order() {
    assert_eq!(
        names_sorted(
            &["apple", "Note 10", "Note 2"],
            Some("en"),
            Sort::desc("name")
        ),
        vec!["Note 10", "Note 2", "apple"]
    );
}

#[test]
fn find_sort_text_swedish_places_a_umlaut_after_z() {
    assert_eq!(
        names_sorted(
            &["ähnlich", "zebra", "apple"],
            Some("sv-SE"),
            Sort::asc("name")
        ),
        vec!["apple", "zebra", "ähnlich"]
    );
}

#[test]
fn find_sort_text_czech_places_ch_after_h() {
    assert_eq!(
        names_sorted(
            &["chata", "cesta", "hora", "dům"],
            Some("cs"),
            Sort::asc("name")
        ),
        vec!["cesta", "dům", "hora", "chata"]
    );
}

#[test]
fn find_sort_text_lithuanian_sorts_y_together_with_i() {
    assert_eq!(
        names_sorted(&["jau", "yra", "ir"], Some("lt"), Sort::asc("name")),
        vec!["ir", "yra", "jau"]
    );
}

#[test]
fn find_sort_binary_collation_overrides_locale_collator() {
    assert_eq!(
        names_sorted(
            &["apple", "Zebra", "Émile"],
            Some("en"),
            Sort::asc("name").with_collation(Collation::Binary)
        ),
        vec!["Zebra", "apple", "Émile"]
    );
}

#[test]
fn find_sort_locale_collation_overrides_binary_default() {
    assert_eq!(
        names_sorted(
            &["ähnlich", "zebra", "apple"],
            None,
            Sort::asc("name").with_collation(Collation::Locale("sv-SE".to_string()))
        ),
        vec!["apple", "zebra", "ähnlich"]
    );
}

#[test]
fn find_sort_locale_collation_overrides_workspace_locale() {
    assert_eq!(
        names_sorted(
            &["ähnlich", "zebra", "apple"],
            Some("sv-SE"),
            Sort::asc("name").with_collation(Collation::Locale("en".to_string()))
        ),
        vec!["ähnlich", "apple", "zebra"]
    );
}

#[test]
fn find_ties_broken_by_key_ascending() {
    assert_keys(
        indoc! {"
            ---
            priority: 1
            ---
            # First
            _
            ---
            priority: 1
            ---
            # Second
            _
            ---
            priority: 1
            ---
            # Third
        "},
        filter(eq("priority", 1i64)).sort(Sort::asc("priority")),
        &["1", "2", "3"],
    );
}

#[test]
fn find_no_sort_with_filter_returns_keys_in_ascending_order() {
    assert_keys(
        indoc! {"
            ---
            status: draft
            ---
            # First
            _
            ---
            status: draft
            ---
            # Second
            _
            ---
            status: draft
            ---
            # Third
        "},
        filter(eq("status", "draft")),
        &["1", "2", "3"],
    );
}

#[test]
fn find_empty_corpus_returns_empty() {
    let graph = Graph::import(
        &std::collections::HashMap::new(),
        MarkdownOptions::default(),
        None,
    );
    match execute(&find(FindOp::new()), &graph).expect("query succeeds") {
        Outcome::Find { matches, .. } => assert!(matches.is_empty()),
        other => panic!("{:?}", other),
    }
}

#[test]
fn find_doc_without_frontmatter_appears_as_empty_mapping() {
    assert_keys(
        indoc! {"
            # A
            _
            ---
            status: draft
            ---
            # B
        "},
        filter(exists("status", false)),
        &["1"],
    );
}

#[test]
fn find_projection_dotted_path_resolves_nested_fm() {
    let matches = run_find(
        indoc! {"
            ---
            metadata:
              priority: 5
            ---
            # Doc One
        "},
        filter(Filter::all()).project(projection(
            &[(
                "p",
                ProjectionSource::Frontmatter(liwe::query::FieldPath::from_dotted(
                    "metadata.priority",
                )),
            )],
            ProjectionBase::Empty,
        )),
    );
    let doc = &matches[0].1;
    assert_eq!(
        doc.get(Value::String("p".into())).and_then(|v| v.as_i64()),
        Some(5),
    );
}

#[test]
fn find_projection_dotted_path_missing_intermediate_emits_null() {
    let matches = run_find(
        indoc! {"
            ---
            other: 1
            ---
            # Doc One
        "},
        filter(Filter::all()).project(projection(
            &[(
                "p",
                ProjectionSource::Frontmatter(liwe::query::FieldPath::from_dotted(
                    "metadata.priority",
                )),
            )],
            ProjectionBase::Empty,
        )),
    );
    let doc = &matches[0].1;
    assert_eq!(doc.get(Value::String("p".into())), Some(&Value::Null),);
}

#[test]
fn find_projection_pseudo_includes_emits_edge_refs() {
    let matches = run_find(
        indoc! {"
            [B](2)
            _
            # B
        "},
        filter(Filter::all()).project(projection(
            &[
                ("k", ProjectionSource::Pseudo(PseudoField::Key)),
                ("inc", ProjectionSource::Pseudo(PseudoField::Includes)),
            ],
            ProjectionBase::Empty,
        )),
    );
    let parent = matches
        .iter()
        .find(|(k, _)| k == "1")
        .expect("expected parent doc");
    let inc = parent
        .1
        .get(Value::String("inc".into()))
        .and_then(|v| v.as_sequence())
        .expect("inc should be a sequence");
    assert_eq!(inc.len(), 1);
    let edge = inc[0].as_mapping().expect("edge should be a mapping");
    assert_eq!(
        edge.get(Value::String("key".into()))
            .and_then(|v| v.as_str()),
        Some("2"),
    );
    assert_eq!(
        edge.get(Value::String("title".into()))
            .and_then(|v| v.as_str()),
        Some("B"),
    );
    assert!(
        edge.get(Value::String("sectionPath".into())).is_some(),
        "edge should have sectionPath key",
    );
}

#[test]
fn find_projection_pseudo_referenced_by_emits_edge_refs() {
    let matches = run_find(
        indoc! {"
            See [B](2).
            _
            # B
        "},
        filter(Filter::all()).project(projection(
            &[
                ("k", ProjectionSource::Pseudo(PseudoField::Key)),
                ("rb", ProjectionSource::Pseudo(PseudoField::ReferencedBy)),
            ],
            ProjectionBase::Empty,
        )),
    );
    let target = matches
        .iter()
        .find(|(k, _)| k == "2")
        .expect("expected target doc");
    let rb = target
        .1
        .get(Value::String("rb".into()))
        .and_then(|v| v.as_sequence())
        .expect("rb should be a sequence");
    assert_eq!(rb.len(), 1);
    let edge = rb[0].as_mapping().expect("edge should be a mapping");
    assert_eq!(
        edge.get(Value::String("key".into()))
            .and_then(|v| v.as_str()),
        Some("1"),
    );
    assert!(
        edge.get(Value::String("sectionPath".into())).is_some(),
        "edge should have sectionPath key",
    );
}

#[test]
fn find_projection_pseudo_frontmatter_emits_full_object() {
    let matches = run_find(
        indoc! {"
            ---
            status: draft
            priority: 5
            ---
            # Doc One
        "},
        filter(Filter::all()).project(projection(
            &[("fm", ProjectionSource::Pseudo(PseudoField::Frontmatter))],
            ProjectionBase::Empty,
        )),
    );
    let doc = &matches[0].1;
    let fm = doc
        .get(Value::String("fm".into()))
        .and_then(|v| v.as_mapping())
        .expect("fm should be a mapping");
    assert_eq!(
        fm.get(Value::String("status".into()))
            .and_then(|v| v.as_str()),
        Some("draft"),
    );
    assert_eq!(
        fm.get(Value::String("priority".into()))
            .and_then(|v| v.as_i64()),
        Some(5),
    );
}

#[test]
fn find_extend_user_fm_references_does_not_override_system() {
    let matches = run_find(
        indoc! {"
            ---
            references:
              - bogus-from-user
            ---
            # Doc One
        "},
        filter(Filter::all()).project(Projection::extend(vec![ProjectionField {
            output: "note".to_string(),
            source: ProjectionSource::Pseudo(PseudoField::Key),
        }])),
    );
    let doc = &matches[0].1;
    let refs = doc
        .get(Value::String("references".into()))
        .and_then(|v| v.as_sequence())
        .expect("references should be present as a sequence");
    assert!(
        refs.is_empty(),
        "system-synthesized references should win over user FM; got: {:?}",
        refs,
    );
}

#[test]
fn find_user_frontmatter_title_overrides_pseudo_title() {
    let matches = run_find(
        indoc! {"
            ---
            title: FM Title
            ---
            # H1 Heading
        "},
        filter(Filter::all()).project(Projection::extend(vec![ProjectionField {
            output: "note".to_string(),
            source: ProjectionSource::Pseudo(PseudoField::Key),
        }])),
    );
    assert_eq!(matches.len(), 1);
    let doc = &matches[0].1;
    assert_eq!(
        doc.get(Value::String("title".into()))
            .and_then(|v| v.as_str()),
        Some("FM Title"),
    );
}

#[test]
fn find_user_frontmatter_key_overrides_pseudo_key() {
    let matches = run_find(
        indoc! {"
            ---
            key: user-supplied
            ---
            # Heading
        "},
        filter(Filter::all()).project(Projection::extend(vec![ProjectionField {
            output: "note".to_string(),
            source: ProjectionSource::Pseudo(PseudoField::Title),
        }])),
    );
    assert_eq!(matches.len(), 1);
    let doc = &matches[0].1;
    assert_eq!(
        doc.get(Value::String("key".into()))
            .and_then(|v| v.as_str()),
        Some("user-supplied"),
    );
}

#[test]
fn find_filter_empty_mapping_matches_literal_empty_mapping() {
    assert_parsed_keys(
        indoc! {"
            ---
            status: {}
            ---
            # A
            _
            ---
            status: draft
            ---
            # B
            _
            # C
        "},
        "filter:\n  status: {}\n",
        &["1"],
    );
}

#[test]
fn find_filter_nested_empty_mapping_matches_literal_empty_mapping() {
    assert_parsed_keys(
        indoc! {"
            ---
            author:
              name: {}
            ---
            # A
            _
            ---
            author:
              name: Someone
            ---
            # B
            _
            ---
            author: {}
            ---
            # C
        "},
        "filter:\n  author:\n    name: {}\n",
        &["1"],
    );
}

fn assert_parsed_keys(docs: &str, yaml: &str, expected: &[&str]) {
    let graph = Graph::import(&from_indoc(docs), MarkdownOptions::default(), None);
    let operation = parse_operation(yaml, OperationKind::Find).expect("parse");
    let actual: Vec<String> = match execute(&operation, &graph).expect("query succeeds") {
        Outcome::Find { matches, .. } => matches.into_iter().map(|m| m.key.to_string()).collect(),
        other => panic!("expected Find, got {:?}", other),
    };
    let expected: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    assert_eq!(actual, expected);
}

fn edge_places(docs: &str, key: &str, field: PseudoField) -> Vec<(String, Vec<String>)> {
    let matches = run_find(
        docs,
        filter(Filter::all()).project(projection(
            &[("edges", ProjectionSource::Pseudo(field))],
            ProjectionBase::Empty,
        )),
    );
    let (_, document) = matches
        .iter()
        .find(|(k, _)| k == key)
        .expect("expected the document");
    document["edges"]
        .as_sequence()
        .expect("edges should be a sequence")
        .iter()
        .map(|edge| {
            let path = edge["sectionPath"]
                .as_sequence()
                .expect("sectionPath should be a sequence")
                .iter()
                .map(|title| title.as_str().unwrap().to_string())
                .collect();
            (edge["key"].as_str().unwrap().to_string(), path)
        })
        .collect()
}

fn place(key: &str, path: &[&str]) -> (String, Vec<String>) {
    (key.into(), path.iter().map(|s| s.to_string()).collect())
}

#[test]
fn referenced_by_names_every_section_that_links_to_the_document() {
    let docs = indoc! {"
        # Index

        ## Questions

        - [B](2): which one?

        ## Merged

        ### Navigation

        - [B](2): done, see [B](2)
        - [B](2) again
        _
        # B
        _
        # Other

        See [B](2).
    "};
    assert_eq!(
        edge_places(docs, "2", PseudoField::ReferencedBy),
        vec![
            place("1", &["Merged", "Navigation"]),
            place("1", &["Questions"]),
            place("3", &[]),
        ],
    );
}

#[test]
fn inclusion_edges_name_every_section_that_includes_the_document() {
    let docs = indoc! {"
        # Index

        ## Second

        [B](2)

        ## First

        [B](2)

        [B](2)
        _
        # B
    "};
    assert_eq!(
        edge_places(docs, "2", PseudoField::IncludedBy),
        vec![place("1", &["First"]), place("1", &["Second"])],
    );
    assert_eq!(
        edge_places(docs, "1", PseudoField::Includes),
        vec![place("2", &["First"]), place("2", &["Second"])],
    );
}
