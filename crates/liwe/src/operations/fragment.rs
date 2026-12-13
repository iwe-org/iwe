use std::collections::HashSet;

use crate::graph::{Graph, GraphContext};
use crate::model::Key;
use crate::model::config::FormatOptions;
use crate::model::inline::footnote_label_key;
use crate::model::tree::Tree;

pub struct ParsedFragment {
    pub tree: Tree,
    pub has_frontmatter: bool,
}

pub fn parse_fragment_in_page(
    options: &FormatOptions,
    parent_dir: &str,
    content: &str,
    page_footnote_labels: &[String],
) -> ParsedFragment {
    let parsed = parse_standalone(options, parent_dir, content);
    let defined: HashSet<String> = defined_footnote_keys(&parsed.tree).collect();
    let missing: Vec<&String> = page_footnote_labels
        .iter()
        .filter(|label| !defined.contains(&footnote_label_key(label)))
        .collect();
    if missing.is_empty() {
        return parsed;
    }
    let mut with_definitions = content.trim_end().to_string();
    for label in &missing {
        with_definitions.push_str(&format!("\n\n[^{}]: _", label));
    }
    with_definitions.push('\n');
    let placeholders: HashSet<String> = missing
        .iter()
        .map(|label| footnote_label_key(label))
        .collect();
    let resolved = parse_standalone(options, parent_dir, &with_definitions);
    let found: HashSet<String> = defined_footnote_keys(&resolved.tree)
        .filter(|key| placeholders.contains(key))
        .collect();
    if found != placeholders {
        return parsed;
    }
    ParsedFragment {
        tree: resolved.tree.without_footnote_definitions(&placeholders),
        has_frontmatter: resolved.has_frontmatter,
    }
}

pub fn defined_footnote_labels(tree: &Tree) -> Vec<String> {
    tree.footnote_definitions()
        .iter()
        .filter_map(|definition| definition.footnote_label().map(str::to_string))
        .collect()
}

fn defined_footnote_keys(tree: &Tree) -> impl Iterator<Item = String> + use<> {
    defined_footnote_labels(tree)
        .into_iter()
        .map(|label| footnote_label_key(&label))
}

fn parse_standalone(options: &FormatOptions, parent_dir: &str, content: &str) -> ParsedFragment {
    let mut graph = Graph::new_with_options(options.clone());
    let temp = if parent_dir.is_empty() {
        Key::name("__iwe_fragment__")
    } else {
        Key::combine(parent_dir, "__iwe_fragment__")
    };
    graph.update_key(temp.clone(), content);
    let has_frontmatter =
        graph.frontmatter(&temp).is_some() || graph.has_unparsed_frontmatter(&temp);
    let graph_ref: &Graph = &graph;
    ParsedFragment {
        tree: graph_ref.collect(&temp),
        has_frontmatter,
    }
}
