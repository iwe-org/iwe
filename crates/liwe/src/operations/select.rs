use crate::model::key_index::KeyIndex;
use crate::model::node::Node;
use crate::model::tree::Tree;
use crate::model::{Key, NodeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionRef {
    pub number: usize,
    pub title: String,
    pub id: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InclusionRef {
    pub number: usize,
    pub title: String,
    pub key: Key,
    pub id: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectError<T> {
    NoSelector,
    NotFound(String),
    Ambiguous(String, Vec<T>),
    OutOfRange(usize, usize),
}

pub fn sections(tree: &Tree) -> Vec<SectionRef> {
    let mut out = Vec::new();
    collect_sections(tree, &mut out);
    out
}

/// Sections `extract` accepts: those nested under another section. Block numbers match `sections`.
pub fn extractable_sections(tree: &Tree) -> Vec<SectionRef> {
    sections(tree)
        .into_iter()
        .filter(|section| tree.get_surrounding_section_id(section.id).is_some())
        .collect()
}

fn collect_sections(tree: &Tree, out: &mut Vec<SectionRef>) {
    if let Node::Section(_, inlines) = &tree.node {
        out.push(SectionRef {
            number: out.len() + 1,
            title: inlines.iter().map(|i| i.plain_text()).collect(),
            id: tree.id,
        });
    }
    for child in &tree.children {
        collect_sections(child, out);
    }
}

pub fn select_section(
    tree: &Tree,
    title: Option<&str>,
    block: Option<usize>,
) -> Result<SectionRef, SelectError<SectionRef>> {
    let sections = sections(tree);
    if let Some(title) = title {
        let needle = title.to_lowercase();
        let matches: Vec<SectionRef> = sections
            .into_iter()
            .filter(|section| section.title.to_lowercase().contains(&needle))
            .collect();
        match matches.len() {
            0 => Err(SelectError::NotFound(title.to_string())),
            1 => Ok(matches.into_iter().next().unwrap()),
            _ => Err(SelectError::Ambiguous(title.to_string(), matches)),
        }
    } else if let Some(block) = block {
        if block == 0 || block > sections.len() {
            Err(SelectError::OutOfRange(block, sections.len()))
        } else {
            Ok(sections.into_iter().nth(block - 1).unwrap())
        }
    } else {
        Err(SelectError::NoSelector)
    }
}

pub fn references(tree: &Tree, key_index: &KeyIndex) -> Vec<InclusionRef> {
    let mut out = Vec::new();
    collect_references(tree, key_index, &mut out);
    out
}

fn collect_references(tree: &Tree, key_index: &KeyIndex, out: &mut Vec<InclusionRef>) {
    if let Node::Reference(reference) = &tree.node {
        out.push(InclusionRef {
            number: out.len() + 1,
            title: reference.text(),
            key: key_index.target_key(&reference.target),
            id: tree.id,
        });
    }
    for child in &tree.children {
        collect_references(child, key_index, out);
    }
}

pub fn select_reference(
    tree: &Tree,
    key_index: &KeyIndex,
    reference: Option<&str>,
    block: Option<usize>,
) -> Result<InclusionRef, SelectError<InclusionRef>> {
    let references = references(tree, key_index);
    if let Some(reference) = reference {
        let needle = reference.to_lowercase();
        let matches: Vec<InclusionRef> = references
            .into_iter()
            .filter(|inclusion| {
                inclusion.title.to_lowercase().contains(&needle)
                    || inclusion.key.to_string().to_lowercase().contains(&needle)
            })
            .collect();
        match matches.len() {
            0 => Err(SelectError::NotFound(reference.to_string())),
            1 => Ok(matches.into_iter().next().unwrap()),
            _ => Err(SelectError::Ambiguous(reference.to_string(), matches)),
        }
    } else if let Some(block) = block {
        if block == 0 || block > references.len() {
            Err(SelectError::OutOfRange(block, references.len()))
        } else {
            Ok(references.into_iter().nth(block - 1).unwrap())
        }
    } else {
        Err(SelectError::NoSelector)
    }
}
