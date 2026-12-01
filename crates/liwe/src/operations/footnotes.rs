use std::collections::{HashMap, HashSet};

use crate::model::inline::footnote_label_key;
use crate::model::tree::{colliding_footnote_renames, Tree};

pub(crate) fn footnote_label_scope(tree: &Tree) -> HashSet<String> {
    tree.footnote_labels()
        .iter()
        .map(|label| footnote_label_key(label))
        .collect()
}

pub(crate) fn rename_colliding_footnotes(incoming: &Tree, reserved: &mut HashSet<String>) -> Tree {
    let renames = colliding_footnote_renames(&incoming.footnote_labels(), reserved);
    if renames.is_empty() {
        incoming.clone()
    } else {
        incoming.with_footnote_labels_renamed(&renames)
    }
}

pub(crate) fn place_footnote_definitions(source: &Tree, extracted: &Tree) -> (Tree, Tree) {
    let mut definitions: HashMap<String, Tree> = HashMap::new();
    for definition in extracted
        .footnote_definitions()
        .into_iter()
        .chain(source.footnote_definitions())
    {
        definitions
            .entry(definition_key(&definition))
            .or_insert(definition);
    }
    let source_references = needed_labels(source, &definitions);
    let extracted_references = needed_labels(extracted, &definitions);

    let mut to_source = Vec::new();
    let mut moved_to_source = HashSet::new();
    let mut source_defined = defined_labels(source);
    for definition in extracted.footnote_definitions() {
        let key = definition_key(&definition);
        if !source_references.contains(&key) || source_defined.contains(&key) {
            continue;
        }
        if !extracted_references.contains(&key) {
            moved_to_source.insert(key.clone());
        }
        source_defined.insert(key);
        to_source.push(definition.with_new_ids());
    }

    let mut to_extracted = Vec::new();
    let mut moved_to_extracted = HashSet::new();
    let mut extracted_defined = defined_labels(extracted);
    for definition in source.footnote_definitions() {
        let key = definition_key(&definition);
        if !extracted_references.contains(&key) || extracted_defined.contains(&key) {
            continue;
        }
        if !source_references.contains(&key) {
            moved_to_extracted.insert(key.clone());
        }
        extracted_defined.insert(key);
        to_extracted.push(definition.with_new_ids());
    }

    (
        source
            .without_footnote_definitions(&moved_to_extracted)
            .with_children_appended(to_source),
        extracted
            .without_footnote_definitions(&moved_to_source)
            .with_children_appended(to_extracted),
    )
}

fn needed_labels(tree: &Tree, definitions: &HashMap<String, Tree>) -> HashSet<String> {
    let mut needed = tree.footnote_labels_referenced_outside_definitions();
    let mut pending: Vec<String> = needed.iter().cloned().collect();
    while let Some(key) = pending.pop() {
        let Some(definition) = definitions.get(&key) else {
            continue;
        };
        for label in definition.referenced_footnote_labels() {
            if needed.insert(label.clone()) {
                pending.push(label);
            }
        }
    }
    needed
}

fn defined_labels(tree: &Tree) -> HashSet<String> {
    tree.footnote_definitions()
        .iter()
        .map(definition_key)
        .collect()
}

fn definition_key(definition: &Tree) -> String {
    footnote_label_key(definition.footnote_label().unwrap_or_default())
}
