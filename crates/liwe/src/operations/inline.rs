use std::collections::HashSet;

use itertools::Itertools;

use crate::graph::{Graph, GraphContext};
use crate::model::config::InlineType;
use crate::model::ids::alloc_node_id;
use crate::model::node::{Node, NodeIter, Target};
use crate::model::tree::{neighbour_section_step, with_sections_step, Tree};
use crate::model::{Key, NodeId};

use super::changes::{Changes, OperationError};
use super::config::InlineConfig;
use super::footnotes::{footnote_label_scope, rename_colliding_footnotes};

pub fn inline(
    graph: &Graph,
    source_key: &Key,
    ref_id: NodeId,
    config: &InlineConfig,
) -> Result<Changes, OperationError> {
    if graph.get_node_id(source_key).is_none() {
        return Err(OperationError::NotFound(source_key.clone()));
    }

    let tree = graph.collect(source_key);

    if !tree.get(ref_id).is_reference() {
        return Err(OperationError::InvalidTarget(
            "Target must be a reference".to_string(),
        ));
    }

    let inline_target = tree.find_reference_target(ref_id);
    let inline_key = inline_target
        .as_ref()
        .map(|target| graph.target_key(target))
        .unwrap_or_default();

    if inline_target
        .and_then(|target| graph.resolve(&target))
        .is_none()
    {
        return Err(OperationError::TargetNotFound(inline_key));
    }

    if &inline_key == source_key {
        return Err(OperationError::InvalidTarget(
            "Document cannot be inlined into itself".to_string(),
        ));
    }

    let format = graph.format_options().clone();
    let inline_tree = rename_colliding_footnotes(
        &graph.collect(&inline_key),
        &mut footnote_label_scope(&tree),
    );

    let mut result = Changes::default();

    let updated_tree = match config.inline_type {
        InlineType::Section => {
            let section_id =
                tree.get_surrounding_section_id(ref_id)
                    .ok_or(OperationError::InvalidTarget(
                        "Reference must be within a section to inline as section".to_string(),
                    ))?;
            let without_reference = tree.remove_node(ref_id);
            let section = without_reference.get(section_id);
            let step = neighbour_section_step(&section.children, section.pre_sub_header_position());
            without_reference.append_pre_header(
                section_id,
                without_frontmatter(&inline_tree).with_child_sections_step(step),
            )
        }
        InlineType::Quote => {
            let quote_tree = Tree {
                id: alloc_node_id(),
                line_range: None,
                node: Node::Quote(),
                children: with_sections_step(&inline_tree.children, 1),
            };
            tree.replace(ref_id, &quote_tree)
        }
    };

    let links_to = |target: &Target| graph.target_key(target) == inline_key;

    let updated_tree = if config.keep_target {
        updated_tree
    } else {
        updated_tree
            .remove_inclusion_edges_to(&links_to)
            .remove_inline_links_to(&links_to)
    };

    let source_markdown = updated_tree.iter().to_text(&source_key.parent(), &format);
    result.add_update(source_key.clone(), source_markdown);

    if !config.keep_target {
        result.add_remove(inline_key.clone());

        let block_refs = graph.get_inclusion_edges_to(&inline_key);
        let inline_refs = graph.get_reference_edges_to(&inline_key);

        let additional_refs: HashSet<Key> = block_refs
            .into_iter()
            .chain(inline_refs)
            .map(|node_id| graph.key_of(node_id))
            .filter(|k| k != source_key && k != &inline_key)
            .collect();

        for ref_key in additional_refs.iter().sorted() {
            let tree = graph.collect(ref_key);
            let updated = tree
                .remove_inclusion_edges_to(&links_to)
                .remove_inline_links_to(&links_to);
            let markdown = updated.iter().to_text(&ref_key.parent(), &format);
            result.add_update(ref_key.clone(), markdown);
        }
    }

    Ok(result)
}

fn without_frontmatter(tree: &Tree) -> Tree {
    match &tree.node {
        Node::Document(key, Some(_)) => Tree {
            node: Node::Document(key.clone(), None),
            ..tree.clone()
        },
        _ => tree.clone(),
    }
}
