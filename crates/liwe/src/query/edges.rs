use std::collections::HashSet;

use serde::Serialize;

use crate::graph::{Graph, GraphContext};
use crate::model::node::{NodeIter, NodePointer};
use crate::model::{Key, NodeId};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeRef {
    pub key: String,
    pub title: String,
    pub section_path: Vec<String>,
}

pub fn included_by(graph: &Graph, key: &Key) -> Vec<EdgeRef> {
    edges_from(graph, graph.get_inclusion_edges_to(key))
}

pub fn includes(graph: &Graph, key: &Key) -> Vec<EdgeRef> {
    let edges = graph
        .get_inclusion_edges_in(key)
        .into_iter()
        .filter_map(|ref_id| {
            let target = graph.reference_target_key(ref_id)?;
            Some(edge_ref(graph, &target, ref_id))
        })
        .collect();
    one_per_section(edges)
}

pub fn referenced_by(graph: &Graph, key: &Key) -> Vec<EdgeRef> {
    edges_from(graph, graph.get_reference_edges_to(key))
}

fn edges_from(graph: &Graph, ref_ids: Vec<NodeId>) -> Vec<EdgeRef> {
    let edges = ref_ids
        .into_iter()
        .filter_map(|ref_id| {
            let source = graph.node(ref_id).to_document()?.document_key()?;
            Some(edge_ref(graph, &source, ref_id))
        })
        .collect();
    one_per_section(edges)
}

fn edge_ref(graph: &Graph, key: &Key, ref_id: NodeId) -> EdgeRef {
    EdgeRef {
        key: key.to_string(),
        title: graph.get_key_title(key).unwrap_or_else(|| key.to_string()),
        section_path: section_path(graph, ref_id),
    }
}

fn one_per_section(mut edges: Vec<EdgeRef>) -> Vec<EdgeRef> {
    edges.sort_by(|a, b| (&a.key, &a.section_path).cmp(&(&b.key, &b.section_path)));
    edges.dedup_by(|a, b| a.key == b.key && a.section_path == b.section_path);
    edges
}

pub fn references(graph: &Graph, key: &Key) -> Vec<EdgeRef> {
    let target_keys = graph.get_reference_edges_in(key);
    let mut out = Vec::new();
    let mut seen_keys = HashSet::new();
    for target_key in target_keys {
        if seen_keys.contains(&target_key) {
            continue;
        }
        seen_keys.insert(target_key.clone());
        let title = graph
            .get_key_title(&target_key)
            .unwrap_or_else(|| target_key.to_string());
        out.push(EdgeRef {
            key: target_key.to_string(),
            title,
            section_path: Vec::new(),
        });
    }
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

pub fn section_path(graph: &Graph, node_id: NodeId) -> Vec<String> {
    let mut path = Vec::new();
    let mut current = graph.node(node_id);

    while let Some(parent) = current.to_parent() {
        if parent.is_section()
            && parent.is_header()
            && let Some(grandparent) = parent.to_parent()
            && !grandparent.is_document()
        {
            let text = parent.plain_text().trim().to_string();
            path.push(text);
        }
        if parent.is_document() {
            break;
        }
        current = parent;
    }

    path.reverse();
    path
}
