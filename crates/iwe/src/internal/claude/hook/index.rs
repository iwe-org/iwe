use std::collections::HashSet;

use diwe::find::{DocumentFinder, FindOptions};
use diwe::tokens::count_tokens;
use liwe::model::Key;
use liwe::query::{FieldPath, Filter, KeyOp, Sort as QuerySort};
use minijinja::syntax::SyntaxConfig;
use minijinja::value::Serde;
use minijinja::{Environment, context};
use serde::Serialize;

use crate::internal::claude::hook::store::{
    MemoryStore, SESSION_START_MAX_TOKENS, SESSION_START_SECTION, Slice, machinery_exclusion,
};
use crate::internal::claude::record::mark_reminded;
use crate::internal::claude::session::{Backlog, SessionOptions, backlog_of, reminder_due};
use crate::projection_args::parse_projection_replace;
use crate::render::FindBlockRenderer;

const MEMORY_INDEX_TEMPLATE: &str =
    include_str!("../../../../templates/claude/memory_index.md.jinja");

#[derive(Serialize)]
pub struct Group {
    pub heading: String,
    pub entries: String,
}

struct Listed {
    text: String,
    keys: Vec<String>,
}

pub fn injection_groups(store: &MemoryStore) -> Vec<Group> {
    let slices = store
        .injection_slices()
        .unwrap_or_else(|_| Slice::default_slices());
    let excluded = store
        .session_start_exclusion()
        .ok()
        .flatten()
        .map(|(filter, _)| Filter::Nor(vec![filter]));

    let mut seen: HashSet<String> = HashSet::new();
    let mut groups: Vec<Group> = Vec::new();
    for slice in &slices {
        let Some(listed) = list_slice(store, slice, excluded.as_ref(), &seen) else {
            continue;
        };
        seen.extend(listed.keys);
        groups.push(Group {
            heading: slice.heading.clone(),
            entries: listed.text,
        });
    }
    groups
}

pub struct SessionStart {
    pub groups: Vec<Group>,
    pub dropped: usize,
    pub block: String,
}

pub fn render_memory_index(store: &MemoryStore, current: Option<String>) -> Option<String> {
    let groups = injection_groups(store);
    let backlog = backlog_of(&SessionOptions {
        transcripts: None,
        current,
    });
    let policy = store.policy_section(SESSION_START_SECTION);
    if groups.is_empty() && backlog.is_none() && policy.is_none() {
        return None;
    }

    let reminder = backlog.is_some() && reminder_due(store);
    if reminder {
        mark_reminded(&chrono::Local::now().format("%Y-%m-%d %H:%M").to_string());
    }

    Some(fit_session_start(store, groups, backlog.as_ref(), reminder, policy).block)
}

pub fn session_start_preview(store: &MemoryStore, current: Option<String>) -> SessionStart {
    let backlog = backlog_of(&SessionOptions {
        transcripts: None,
        current,
    });
    let reminder = backlog.is_some() && reminder_due(store);
    fit_session_start(
        store,
        injection_groups(store),
        backlog.as_ref(),
        reminder,
        store.policy_section(SESSION_START_SECTION),
    )
}

fn fit_session_start(
    store: &MemoryStore,
    mut groups: Vec<Group>,
    backlog: Option<&Backlog>,
    reminder: bool,
    policy: Option<String>,
) -> SessionStart {
    let render = |groups: &[Group], dropped: usize| {
        render_index_block(
            groups,
            dropped > 0,
            store.has_document("queries"),
            backlog.map(backlog_line),
            reminder,
            policy.clone(),
        )
    };

    let mut dropped = 0;
    let mut block = render(&groups, dropped);
    if let Some(max_tokens) = store.knob_count(SESSION_START_MAX_TOKENS) {
        while count_tokens(&block) > max_tokens && drop_last_entry(&mut groups) {
            dropped += 1;
            block = render(&groups, dropped);
        }
    }
    SessionStart {
        groups,
        dropped,
        block,
    }
}

fn drop_last_entry(groups: &mut Vec<Group>) -> bool {
    let Some(group) = groups.last_mut() else {
        return false;
    };
    match group.entries.rfind('\n') {
        Some(end) => group.entries.truncate(end),
        None => {
            groups.pop();
        }
    }
    true
}

fn list_slice(
    store: &MemoryStore,
    slice: &Slice,
    excluded: Option<&Filter>,
    seen: &HashSet<String>,
) -> Option<Listed> {
    let budget = match slice.max_tokens {
        Some(max_tokens) => Some(max_tokens.checked_sub(count_tokens(&slice.heading))?),
        None => None,
    };
    let unseen = (!seen.is_empty()).then(|| {
        let mut keys: Vec<&String> = seen.iter().collect();
        keys.sort();
        Filter::Key(KeyOp::Nin(
            keys.into_iter()
                .map(|key| Key::from_stripped(key))
                .collect(),
        ))
    });
    let sort = slice.sort.as_ref().map(|(name, dir)| QuerySort {
        key: FieldPath::from_dotted(name),
        dir: *dir,
        collation: None,
    });
    let projection = match &slice.sort {
        Some((name, _)) => format!("title=$title,key=$key,{0}={0}", name),
        None => "title=$title,key=$key".to_string(),
    };

    find_entries(
        store,
        conjoin([
            Some(machinery_exclusion()),
            slice.filter.clone().map(|(filter, _)| filter),
            excluded.cloned(),
            unseen,
        ]),
        sort,
        &projection,
        slice.limit,
        budget,
    )
}

fn conjoin<const N: usize>(parts: [Option<Filter>; N]) -> Filter {
    let mut parts: Vec<Filter> = parts.into_iter().flatten().collect();
    if parts.len() == 1 {
        parts.pop().expect("one part")
    } else {
        Filter::And(parts)
    }
}

fn backlog_line(backlog: &Backlog) -> String {
    let plural = if backlog.sessions == 1 { "" } else { "s" };
    let since = match &backlog.since {
        Some(since) => format!(" since {}", since),
        None => String::new(),
    };
    format!(
        "{} session{} ({} user turn{}){} are not distilled — `/iwe:distill` reads them with you.",
        backlog.sessions,
        plural,
        backlog.turns,
        if backlog.turns == 1 { "" } else { "s" },
        since
    )
}

fn render_index_block(
    groups: &[Group],
    trimmed: bool,
    queries: bool,
    backlog: Option<String>,
    reminder: bool,
    policy: Option<String>,
) -> String {
    let mut env = Environment::new();
    env.set_syntax(
        SyntaxConfig::builder()
            .keep_trailing_newline(true)
            .trim_blocks(true)
            .lstrip_blocks(true)
            .build()
            .expect("Failed to build template syntax"),
    );
    env.add_template("memory-index", MEMORY_INDEX_TEMPLATE)
        .expect("Failed to add template");

    let template = env
        .get_template("memory-index")
        .expect("Failed to get template");
    template
        .render(context! { groups => Serde(groups), trimmed, queries, backlog, reminder, policy })
        .expect("Failed to render template")
}

fn clip_to_budget(entries: &str, budget: usize) -> (String, usize) {
    let mut used = 0;
    let mut kept: Vec<&str> = Vec::new();
    for line in entries.lines() {
        let cost = count_tokens(line);
        if used + cost > budget {
            break;
        }
        used += cost;
        kept.push(line);
    }
    (kept.join("\n"), kept.len())
}

fn find_entries(
    store: &MemoryStore,
    filter: Filter,
    sort: Option<QuerySort>,
    projection: &str,
    limit: Option<usize>,
    budget: Option<usize>,
) -> Option<Listed> {
    let graph = store.graph();
    let options = FindOptions {
        fuzzy: None,
        lexical: None,
        refs_to: None,
        refs_from: None,
        filter: Some(filter),
        limit,
        sort,
        project: parse_projection_replace(projection).ok(),
        max_tokens: budget,
        max_document_tokens: None,
    };

    let output = DocumentFinder::new(graph).find(&options);
    if output.keys.is_empty() {
        return None;
    }

    let markdown_options = graph.format_options().markdown_options();
    let renderer =
        FindBlockRenderer::new(&markdown_options, graph, None, &output.truncation.clipped);
    let rendered = renderer.render(&output.keys, &output.results, &[], false, &[]);

    let trimmed = rendered.trim_end_matches('\n');
    if trimmed.is_empty() {
        return None;
    }
    let (text, lines) = match budget {
        Some(budget) => clip_to_budget(trimmed, budget),
        None => (trimmed.to_string(), output.keys.len()),
    };
    if lines == 0 {
        return None;
    }
    let keys = output
        .keys
        .iter()
        .take(lines)
        .map(|key| key.to_string())
        .collect();
    Some(Listed { text, keys })
}
