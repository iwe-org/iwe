use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::SystemTime;

use chrono::{DateTime, Local, Locale};
use minijinja::{Environment, context};
use regex::Regex;
use sanitize_filename::sanitize;

use crate::graph::GraphContext;
use crate::model::Key;

pub fn string_to_slug(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

static NON_ANCHOR_CHARS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^\p{L}\p{M}\p{N}\p{Pc}\- ]").expect("valid regex"));

/// The anchor GitHub gives a heading: lowercase, punctuation and symbols removed
/// (`-` and `_` kept), each space turned into `-`.
pub fn heading_anchor(text: &str) -> String {
    NON_ANCHOR_CHARS
        .replace_all(&text.trim().to_lowercase(), "")
        .replace(' ', "-")
}

/// The anchors of a note's headings in document order, with GitHub's `-1`, `-2`, …
/// suffixes on repeated ones.
pub fn heading_anchors<S: AsRef<str>>(texts: &[S]) -> Vec<String> {
    let mut occurrences: HashMap<String, usize> = HashMap::new();
    texts
        .iter()
        .map(|text| {
            let base = heading_anchor(text.as_ref());
            let mut anchor = base.clone();
            while occurrences.contains_key(&anchor) {
                let count = occurrences.entry(base.clone()).or_insert(0);
                *count += 1;
                anchor = format!("{}-{}", base, count);
            }
            occurrences.insert(anchor.clone(), 0);
            anchor
        })
        .collect()
}

pub struct KeyFormatContext<'a> {
    pub id: &'a str,
    pub title: String,
    pub parent_title: Option<String>,
    pub parent_key: Option<String>,
    pub source_key: &'a Key,
    pub source_title: Option<String>,
}

pub fn format_target_key<C: GraphContext>(
    key_template: &str,
    key_date_format: &str,
    locale: Locale,
    fmt_ctx: &KeyFormatContext,
    graph_ctx: C,
    now: SystemTime,
) -> Key {
    let now: DateTime<Local> = now.into();
    let formatted_date = now.format_localized(key_date_format, locale).to_string();

    let slug = string_to_slug(&fmt_ctx.title);
    let source_title = fmt_ctx.source_title.clone().unwrap_or_default();

    let relative_key = Environment::new()
        .template_from_str(key_template)
        .expect("correct template")
        .render(context! {
            today => formatted_date,
            id => fmt_ctx.id.to_string(),
            title => sanitize(&fmt_ctx.title),
            slug => slug,
            parent => context! {
                title => fmt_ctx.parent_title.clone().map(|t| sanitize(&t)).unwrap_or_default(),
                slug => fmt_ctx.parent_title.clone().map(|t| string_to_slug(&t)).unwrap_or_default(),
                key => fmt_ctx.parent_key.clone().unwrap_or_default(),
            },
            source => context! {
                key => fmt_ctx.source_key.to_string(),
                file => fmt_ctx.source_key.source(),
                title => source_title.clone(),
                slug => string_to_slug(&source_title),
                path => fmt_ctx.source_key.path().unwrap_or_default(),
            }
        })
        .expect("template to work");

    let base_key = Key::combine(&fmt_ctx.source_key.parent(), &relative_key);
    ensure_unique_key(base_key, graph_ctx)
}

fn ensure_unique_key<C: GraphContext>(base_key: Key, ctx: C) -> Key {
    let mut candidate_key = base_key.clone();
    let mut counter = 1;

    while ctx.get_node_id(&candidate_key).is_some() {
        let suffixed_name = format!("{}-{}", base_key, counter);
        candidate_key = Key::name(&suffixed_name);
        counter += 1;
    }

    candidate_key
}

#[cfg(test)]
mod heading_anchor_tests {
    use super::{heading_anchor, heading_anchors};

    #[test]
    fn punctuation_is_removed_and_spaces_become_dashes() {
        assert_eq!(heading_anchor("3.1 Setup"), "31-setup");
        assert_eq!(heading_anchor("Don't Panic"), "dont-panic");
        assert_eq!(heading_anchor("API_Reference"), "api_reference");
        assert_eq!(heading_anchor("a - b"), "a---b");
        assert_eq!(heading_anchor("C++ & Rust!"), "c--rust");
    }

    #[test]
    fn non_latin_letters_are_kept() {
        assert_eq!(heading_anchor("配置：安装（Windows）"), "配置安装windows");
        assert_eq!(heading_anchor("Café Ümlaut"), "café-ümlaut");
    }

    #[test]
    fn repeated_headings_get_numbered_suffixes() {
        assert_eq!(
            heading_anchors(&["Duplicate", "Duplicate", "Duplicate-1", "Duplicate"]),
            vec!["duplicate", "duplicate-1", "duplicate-1-1", "duplicate-2"]
        );
    }
}
