use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use itertools::Itertools;

use super::{
    Key, LineRange, NodeId,
    ids::alloc_node_id,
    inline::{Inline, Inlines, footnote_label_key, prepend_checkbox},
    node::{Node, NodePointer, Reference, ReferenceType, Table, Target},
};

#[derive(Clone, Debug)]
pub struct Tree {
    pub id: NodeId,
    pub line_range: Option<LineRange>,
    pub node: Node,
    pub children: Vec<Tree>,
}

impl PartialEq for Tree {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node && self.children == other.children
    }
}

impl Tree {
    pub fn new(id: NodeId, node: Node, children: Vec<Tree>) -> Tree {
        Tree {
            id,
            line_range: None,
            node,
            children,
        }
    }

    pub fn new_generated(node: Node, children: Vec<Tree>) -> Tree {
        Tree {
            id: alloc_node_id(),
            line_range: None,
            node,
            children,
        }
    }

    pub fn with_line_range_generated(
        line_range: Option<LineRange>,
        node: Node,
        children: Vec<Tree>,
    ) -> Tree {
        Tree {
            id: alloc_node_id(),
            line_range,
            node,
            children,
        }
    }

    pub fn with_new_ids(&self) -> Tree {
        Tree {
            id: alloc_node_id(),
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: self.children.iter().map(|c| c.with_new_ids()).collect(),
        }
    }

    pub fn iter(&self) -> TreeIter<'_> {
        TreeIter::new(self)
    }

    pub fn is_section(&self) -> bool {
        matches!(self.node, Node::Section(_, _))
    }

    pub fn section_step(&self) -> Option<u8> {
        self.node.section_step()
    }

    pub fn with_section_step(&self, step: u8) -> Tree {
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.with_section_step(step),
            children: self.children.clone(),
        }
    }

    pub fn with_child_sections_step(&self, step: u8) -> Tree {
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: with_sections_step(&self.children, step),
        }
    }

    pub fn neighbour_section_step_of(&self, id: NodeId) -> Option<u8> {
        if self.parent_of(id) {
            return Some(neighbour_section_step(&self.children, self.position(id)));
        }
        self.children
            .iter()
            .find_map(|child| child.neighbour_section_step_of(id))
    }

    pub fn is_list(&self) -> bool {
        matches!(self.node, Node::BulletList() | Node::OrderedList(_))
    }

    pub fn is_quote(&self) -> bool {
        matches!(self.node, Node::Quote())
    }

    pub fn is_footnote(&self) -> bool {
        matches!(self.node, Node::Footnote(_))
    }

    fn own_inlines(&self) -> Vec<&Inline> {
        match &self.node {
            Node::Section(_, inlines) | Node::Leaf(inlines) | Node::Item(_, inlines) => {
                inlines.iter().collect()
            }
            Node::Reference(reference) => reference.inlines.iter().collect(),
            Node::Table(table) => table
                .header
                .iter()
                .chain(table.rows.iter().flatten())
                .flatten()
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn footnote_references(&self) -> Vec<String> {
        let mut labels = Vec::new();
        self.collect_footnote_references(&mut labels);
        labels
    }

    fn collect_footnote_references(&self, labels: &mut Vec<String>) {
        for inline in self.own_inlines() {
            inline.collect_footnote_references(labels);
        }
        for child in &self.children {
            child.collect_footnote_references(labels);
        }
    }

    pub fn footnote_labels_referenced_outside_definitions(&self) -> HashSet<String> {
        let mut labels = Vec::new();
        self.collect_footnote_references_outside_definitions(&mut labels);
        labels
            .iter()
            .map(|label| footnote_label_key(label))
            .collect()
    }

    fn collect_footnote_references_outside_definitions(&self, labels: &mut Vec<String>) {
        if self.is_footnote() {
            return;
        }
        for inline in self.own_inlines() {
            inline.collect_footnote_references(labels);
        }
        for child in &self.children {
            child.collect_footnote_references_outside_definitions(labels);
        }
    }

    pub fn referenced_footnote_labels(&self) -> HashSet<String> {
        self.footnote_references()
            .iter()
            .map(|label| footnote_label_key(label))
            .collect()
    }

    pub fn footnote_definitions(&self) -> Vec<Tree> {
        if self.is_footnote() {
            return vec![self.clone()];
        }
        self.children
            .iter()
            .flat_map(|child| child.footnote_definitions())
            .collect()
    }

    pub fn footnote_label(&self) -> Option<&str> {
        match &self.node {
            Node::Footnote(label) => Some(label),
            _ => None,
        }
    }

    pub fn footnote_labels(&self) -> Vec<String> {
        let mut labels = Vec::new();
        self.collect_footnote_labels(&mut labels);
        let mut seen = HashSet::new();
        labels
            .into_iter()
            .filter(|label| seen.insert(footnote_label_key(label)))
            .collect()
    }

    fn collect_footnote_labels(&self, labels: &mut Vec<String>) {
        if let Some(label) = self.footnote_label() {
            labels.push(label.to_string());
        }
        for inline in self.own_inlines() {
            inline.collect_footnote_references(labels);
        }
        for child in &self.children {
            child.collect_footnote_labels(labels);
        }
    }

    pub fn without_footnote_definitions(&self, labels: &HashSet<String>) -> Tree {
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: self
                .children
                .iter()
                .filter(|child| {
                    child
                        .footnote_label()
                        .is_none_or(|label| !labels.contains(&footnote_label_key(label)))
                })
                .map(|child| child.without_footnote_definitions(labels))
                .collect(),
        }
    }

    pub fn with_footnote_labels_renamed(&self, renames: &HashMap<String, String>) -> Tree {
        let map = |inlines: &Inlines| -> Inlines {
            inlines
                .iter()
                .map(|inline| inline.with_footnote_labels_renamed(renames))
                .collect()
        };
        let node = match &self.node {
            Node::Footnote(label) => Node::Footnote(
                renames
                    .get(&footnote_label_key(label))
                    .cloned()
                    .unwrap_or_else(|| label.clone()),
            ),
            Node::Section(step, inlines) => Node::Section(*step, map(inlines)),
            Node::Leaf(inlines) => Node::Leaf(map(inlines)),
            Node::Item(checked, inlines) => Node::Item(*checked, map(inlines)),
            Node::Reference(reference) => Node::Reference(Reference {
                inlines: map(&reference.inlines),
                ..reference.clone()
            }),
            Node::Table(table) => Node::Table(map_table_cells(table, |cell| map(&cell.to_vec()))),
            other => other.clone(),
        };
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node,
            children: self
                .children
                .iter()
                .map(|child| child.with_footnote_labels_renamed(renames))
                .collect(),
        }
    }

    pub fn with_children_appended(&self, appended: Vec<Tree>) -> Tree {
        let mut children = self.children.clone();
        children.extend(appended);
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children,
        }
    }

    pub fn references_to_leaves(&self) -> Tree {
        let node = match &self.node {
            Node::Reference(reference) => {
                let mut inlines = vec![Inline::Reference(Reference {
                    comments: Vec::new(),
                    ..reference.clone()
                })];
                for comment in &reference.comments {
                    inlines.push(Inline::Space);
                    inlines.push(Inline::Comment(comment.clone()));
                }
                Node::Leaf(inlines)
            }
            other => other.clone(),
        };
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node,
            children: self
                .children
                .iter()
                .map(|child| child.references_to_leaves())
                .collect(),
        }
    }

    pub fn extract_sections(&self, keys: HashMap<NodeId, (Key, String)>) -> Tree {
        if keys.contains_key(&self.id) {
            let (key, text) = keys.get(&self.id).expect("to have key").clone();
            Tree {
                id: alloc_node_id(),
                line_range: None,
                node: Node::Reference(Reference::to_key(key, &text)),
                children: vec![],
            }
        } else {
            self.map_children(|child| child.extract_sections(keys.clone()))
        }
    }

    pub fn replace(&self, node_id: NodeId, tree: &Tree) -> Tree {
        if self.id_eq(node_id) {
            tree.clone()
        } else {
            self.map_children(|child| child.replace(node_id, tree))
        }
    }

    pub fn change_list_type(&self, node_id: NodeId) -> Tree {
        if self.id_eq(node_id) {
            Tree {
                id: self.id,
                line_range: self.line_range.clone(),
                node: match &self.node {
                    Node::BulletList() => Node::OrderedList(1),
                    Node::OrderedList(_) => Node::BulletList(),
                    _ => self.node.clone(),
                },
                children: self.children.clone(),
            }
        } else {
            self.map_children(|child| child.change_list_type(node_id))
        }
    }

    fn map_children(&self, f: impl Fn(&Tree) -> Tree) -> Tree {
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: self.children.iter().map(f).collect(),
        }
    }

    pub fn get_all_inclusion_edge_targets(&self) -> Vec<Target> {
        if self.is_reference() {
            return self.node.reference_target().into_iter().collect();
        }
        self.children
            .iter()
            .flat_map(|child| child.get_all_inclusion_edge_targets())
            .collect()
    }

    pub fn mark_node(&self, node_id: NodeId, start: &str, end: &str) -> Tree {
        if self.parent_of(node_id) {
            let pos = self.position(node_id);

            let mut children = self.children.clone();

            children.insert(
                pos + 1,
                Tree {
                    id: alloc_node_id(),
                    line_range: None,
                    node: Node::Leaf(vec![Inline::Str(end.to_string())]),
                    children: vec![],
                },
            );
            children.insert(
                pos,
                Tree {
                    id: alloc_node_id(),
                    line_range: None,
                    node: Node::Leaf(vec![Inline::Str(start.to_string())]),
                    children: vec![],
                },
            );

            Tree {
                id: self.id,
                line_range: self.line_range.clone(),
                children,
                node: self.node.clone(),
            }
        } else {
            self.map_children(|child| child.mark_node(node_id, start, end))
        }
    }

    pub fn update_node(&self, target_id: NodeId, inlines: &Vec<Inline>) -> Tree {
        if self.id_eq(target_id) {
            Tree {
                id: self.id,
                line_range: self.line_range.clone(),
                node: match &self.node {
                    Node::Section(step, _) => Node::Section(*step, inlines.clone()),
                    Node::Leaf(_) => Node::Leaf(inlines.clone()),
                    Node::Item(checked, _) => Node::Item(*checked, inlines.clone()),
                    _ => self.node.clone(),
                },
                children: self.children.clone(),
            }
        } else {
            self.map_children(|child| child.update_node(target_id, inlines))
        }
    }

    pub fn pre_sub_header_position(&self) -> usize {
        self.children
            .iter()
            .take_while(|child| !child.is_section())
            .count()
    }

    pub fn position(&self, id: NodeId) -> usize {
        self.children
            .iter()
            .take_while(|child| !child.id_eq(id))
            .count()
    }

    pub fn remove_node(&self, target_id: NodeId) -> Tree {
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: self
                .clone()
                .children
                .iter()
                .filter(|child| !child.id_eq(target_id))
                .map(|child| child.remove_node(target_id))
                .collect(),
        }
    }

    pub fn append_pre_header(&self, target_id: NodeId, new: Tree) -> Tree {
        if self.id_eq(target_id) {
            let mut children = self.children.clone();
            children.insert(self.pre_sub_header_position(), new);
            return Tree {
                id: self.id,
                line_range: self.line_range.clone(),
                node: self.node.clone(),
                children,
            };
        }

        let children = self.children.clone();

        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: children
                .into_iter()
                .map(|child| child.append_pre_header(target_id, new.clone()))
                .collect(),
        }
    }

    fn find_first_section(&self) -> Option<NodeId> {
        if self.is_section() {
            return Some(self.id);
        }

        self.children
            .iter()
            .find_map(|child| child.find_first_section())
    }

    pub fn attach(&self, new: Tree) -> Tree {
        self.find_first_section()
            .map(|first_section_id| self.append_pre_header(first_section_id, new.clone()))
            .unwrap_or_else(|| {
                let mut children = self.children.clone();

                children.push(new);

                Tree {
                    id: self.id,
                    line_range: self.line_range.clone(),
                    node: self.node.clone(),
                    children,
                }
            })
    }

    pub fn append_after(&self, target_id: NodeId, new: Tree) -> Tree {
        let mut children = self.children.clone();

        if self.parent_of(target_id) {
            children.insert(self.position(target_id), new.clone());
        }

        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: children
                .into_iter()
                .map(|child| child.append_pre_header(target_id, new.clone()))
                .collect(),
        }
    }

    pub fn id_eq(&self, id: NodeId) -> bool {
        self.id == id
    }

    pub fn from_pointer<'a>(pointer: impl NodePointer<'a>) -> Option<Tree> {
        let id = pointer.iter_id();
        let line_range = pointer.line_range();
        let payload = pointer.node()?;
        let mut children = Vec::new();

        if let Some(child) = pointer.child() {
            children.push(child)
        }

        if let Some(child) = pointer.child() {
            let mut i = child;
            while let Some(next) = i.next() {
                children.push(next);
                i = i.next().unwrap();
            }
        }

        Some(Tree {
            id,
            line_range,
            node: payload,
            children: children
                .into_iter()
                .filter_map(|child| Tree::from_pointer(child))
                .collect_vec(),
        })
    }

    pub fn wrap_into_list(&self, node_id: NodeId) -> Tree {
        if self.id_eq(node_id) {
            Tree {
                id: alloc_node_id(),
                line_range: None,
                node: Node::BulletList(),
                children: vec![self.clone()],
            }
        } else {
            self.map_children(|child| child.wrap_into_list(node_id))
        }
    }

    fn list_item_to_section(&self, step: u8) -> Tree {
        match &self.node {
            Node::Item(checked, inlines) => Tree {
                id: self.id,
                line_range: self.line_range.clone(),
                node: Node::Section(step, prepend_checkbox(*checked, inlines.clone())),
                children: self.children.clone(),
            },
            _ => self.clone(),
        }
    }

    pub fn unwrap_list(&self, node_id: NodeId) -> Tree {
        if self.children.iter().any(|child| child.id_eq(node_id)) {
            let mut children = vec![];
            let step = neighbour_section_step(&self.children, self.position(node_id));

            for child in self.children.iter() {
                if child.id_eq(node_id) {
                    children.extend(
                        child
                            .children
                            .iter()
                            .map(|item| item.list_item_to_section(step)),
                    );
                } else {
                    children.push(child.unwrap_list(node_id));
                }
            }

            Tree {
                id: self.id,
                line_range: self.line_range.clone(),
                node: self.node.clone(),
                children,
            }
        } else {
            self.map_children(|child| child.unwrap_list(node_id))
        }
    }

    pub fn rewrite_targets(&self, rewrite: &dyn Fn(&Target) -> Option<Target>) -> Tree {
        let map = |inlines: &[Inline]| -> Inlines {
            inlines
                .iter()
                .map(|inline| inline.rewrite_targets(rewrite))
                .collect_vec()
        };
        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: match &self.node {
                Node::Section(step, inlines) => Node::Section(*step, map(inlines)),
                Node::Leaf(inlines) => Node::Leaf(map(inlines)),
                Node::Item(checked, inlines) => Node::Item(*checked, map(inlines)),
                Node::Reference(reference) => match rewrite(&reference.target) {
                    Some(target) => Node::Reference(Reference {
                        target,
                        inlines: reference.inlines.clone(),
                        reference_type: reference.reference_type,
                        display_url: None,
                        comments: reference.comments.clone(),
                    }),
                    None => self.node.clone(),
                },
                Node::Table(table) => Node::Table(map_table_cells(table, map)),
                _ => self.node.clone(),
            },
            children: self
                .map_children(|child| child.rewrite_targets(rewrite))
                .children,
        }
    }

    pub fn contains(&self, id: NodeId) -> bool {
        self.id_eq(id) || self.children.iter().any(|child| child.contains(id))
    }

    pub fn parent_of(&self, id: NodeId) -> bool {
        self.children.iter().any(|child| child.id_eq(id))
    }

    pub fn get_top_level_surrounding_list_id(&self, id: NodeId) -> Option<NodeId> {
        if self.contains(id) && self.is_list() {
            return Some(self.id);
        }

        self.children
            .iter()
            .find(|child| child.contains(id))
            .and_then(|child| child.get_top_level_surrounding_list_id(id))
    }

    pub fn get_surrounding_top_level_block(&self, id: NodeId) -> Option<NodeId> {
        if self.contains(id) && (self.is_list() || self.is_list()) {
            return Some(self.id);
        }

        self.children
            .iter()
            .find(|child| child.contains(id))
            .and_then(|child| child.get_surrounding_top_level_block(id))
    }

    pub fn get_surrounding_list_id(&self, id: NodeId) -> Option<NodeId> {
        if self.is_list() && self.parent_of(id) {
            return Some(self.id);
        }

        self.children
            .iter()
            .find(|child| child.contains(id))
            .and_then(|child| child.get_surrounding_list_id(id))
    }

    pub fn get_surrounding_section_id(&self, id: NodeId) -> Option<NodeId> {
        if self.is_section() && self.parent_of(id) {
            return Some(self.id);
        }

        self.children
            .iter()
            .find(|child| child.contains(id))
            .and_then(|child| child.get_surrounding_section_id(id))
    }

    pub fn enclosing_section_id(&self, id: NodeId) -> Option<NodeId> {
        if !self.contains(id) {
            return None;
        }
        self.children
            .iter()
            .find_map(|child| child.enclosing_section_id(id))
            .or_else(|| self.is_section().then_some(self.id))
    }

    pub fn extraction_parent_id(&self, id: NodeId) -> Option<NodeId> {
        self.get_surrounding_section_id(id)
            .or_else(|| self.parent_of(id).then_some(self.id))
    }

    pub fn squash_from_pointer<'a>(pointer: impl NodePointer<'a>, depth: u8) -> Vec<Tree> {
        let mut path: Vec<Key> = pointer
            .to_document()
            .and_then(|d| d.document_key())
            .into_iter()
            .collect();
        let mut scope: HashSet<String> = pointer
            .id()
            .and_then(|id| Tree::from_pointer(pointer.to_node(id)))
            .map(|tree| {
                tree.footnote_labels()
                    .iter()
                    .map(|label| footnote_label_key(label))
                    .collect()
            })
            .unwrap_or_default();
        Tree::squash_along_path(pointer, depth, &mut path, &mut scope)
    }

    fn squash_along_path<'a>(
        pointer: impl NodePointer<'a>,
        depth: u8,
        path: &mut Vec<Key>,
        scope: &mut HashSet<String>,
    ) -> Vec<Tree> {
        let id = pointer.iter_id();
        let line_range = pointer.line_range();
        let node = pointer.node().unwrap();

        let mut content = Vec::new();
        let mut expanded_sections = Vec::new();
        let mut sections = Vec::new();
        let mut cursor = pointer.child();
        while let Some(child) = cursor {
            cursor = child.next();
            if child.is_reference() {
                let expanded = Tree::squash_reference(child, depth, path, scope);
                if expanded.iter().any(|tree| tree.is_section()) {
                    expanded_sections.extend(expanded);
                } else {
                    content.extend(expanded);
                }
            } else if child.is_section() {
                sections.extend(Tree::squash_along_path(child, depth, path, scope));
            } else {
                content.extend(Tree::squash_along_path(child, depth, path, scope));
            }
        }
        let step = sections
            .first()
            .and_then(|section| section.section_step())
            .unwrap_or(1);
        content.extend(with_sections_step(&expanded_sections, step));
        content.extend(sections);

        vec![Tree {
            id,
            line_range,
            node,
            children: content,
        }]
    }

    fn squash_reference<'a>(
        child: impl NodePointer<'a>,
        depth: u8,
        path: &mut Vec<Key>,
        scope: &mut HashSet<String>,
    ) -> Vec<Tree> {
        let target = child
            .ref_target()
            .filter(|_| depth > 0)
            .and_then(|target| child.to_target(&target))
            .and_then(|pointer| {
                pointer
                    .to_document()
                    .and_then(|document| document.document_key())
                    .map(|key| (pointer, key))
            })
            .filter(|(_, key)| !path.contains(key));
        match target {
            Some((pointer, key)) => {
                let renames = pointer
                    .id()
                    .and_then(|id| Tree::from_pointer(pointer.to_node(id)))
                    .map(|tree| colliding_footnote_renames(&tree.footnote_labels(), scope))
                    .unwrap_or_default();
                path.push(key);
                let squashed = Tree::squash_along_path(pointer, depth - 1, path, scope);
                path.pop();
                squashed
                    .first()
                    .unwrap()
                    .children
                    .iter()
                    .map(|tree| tree.with_footnote_labels_renamed(&renames))
                    .collect()
            }
            None => Tree::squash_along_path(child, 0, path, scope),
        }
    }

    pub fn find_id(&self, id: NodeId) -> Option<Tree> {
        if self.id_eq(id) {
            return Some(self.clone());
        }

        self.children.iter().find_map(|child| child.find_id(id))
    }

    pub fn get(&self, id: NodeId) -> Tree {
        self.find_id(id).unwrap()
    }

    pub fn find_reference_target(&self, id: NodeId) -> Option<Target> {
        self.find_id(id)
            .and_then(|tree| tree.node.reference_target())
    }

    pub fn is_header(&self, id: NodeId) -> bool {
        if self.is_section() && self.id_eq(id) {
            return true;
        }

        if self.is_list() {
            return false;
        }

        self.children.iter().any(|child| child.is_header(id))
    }

    pub fn is_reference(&self) -> bool {
        self.node.is_reference()
    }

    pub fn is_bullet_list(&self) -> bool {
        matches!(self.node, Node::BulletList())
    }

    pub fn sort_children(
        &self,
        node_id: NodeId,
        reverse: bool,
        compare: impl Fn(&str, &str) -> Ordering,
    ) -> Tree {
        self.sort_children_rec(node_id, reverse, &compare)
    }

    pub fn is_sorted(
        &self,
        node_id: NodeId,
        reverse: bool,
        compare: impl Fn(&str, &str) -> Ordering,
    ) -> bool {
        self.is_sorted_rec(node_id, reverse, &compare)
    }

    fn sort_children_rec(
        &self,
        target_id: NodeId,
        reverse: bool,
        compare: &dyn Fn(&str, &str) -> Ordering,
    ) -> Tree {
        if self.id_eq(target_id) {
            let texts: Vec<String> = self
                .children
                .iter()
                .map(|child| child.node.plain_text())
                .collect();
            let mut order: Vec<usize> = (0..texts.len()).collect();
            order.sort_by(|&a, &b| {
                let ordering = compare(&texts[a], &texts[b]);
                if reverse {
                    ordering.reverse()
                } else {
                    ordering
                }
            });
            let sorted_children = order
                .into_iter()
                .map(|index| self.children[index].clone())
                .collect();

            return Tree {
                id: self.id,
                line_range: self.line_range.clone(),
                node: self.node.clone(),
                children: sorted_children,
            };
        }

        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: self
                .children
                .iter()
                .map(|child| child.sort_children_rec(target_id, reverse, compare))
                .collect(),
        }
    }

    fn is_sorted_rec(
        &self,
        target_id: NodeId,
        reverse: bool,
        compare: &dyn Fn(&str, &str) -> Ordering,
    ) -> bool {
        if self.id_eq(target_id) {
            let texts: Vec<String> = self
                .children
                .iter()
                .map(|child| child.node.plain_text())
                .collect();

            return texts.windows(2).all(|pair| {
                let ordering = compare(&pair[0], &pair[1]);
                if reverse {
                    ordering != Ordering::Less
                } else {
                    ordering != Ordering::Greater
                }
            });
        }

        for child in &self.children {
            if child.contains(target_id) {
                return child.is_sorted_rec(target_id, reverse, compare);
            }
        }

        false
    }

    pub fn remove_inclusion_edges_to(&self, links_to: &dyn Fn(&Target) -> bool) -> Tree {
        if self
            .node
            .reference_target()
            .is_some_and(|target| links_to(&target))
        {
            return Tree {
                id: alloc_node_id(),
                line_range: None,
                node: Node::Leaf(vec![]),
                children: vec![],
            };
        }

        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: self.node.clone(),
            children: self
                .children
                .iter()
                .map(|child| child.remove_inclusion_edges_to(links_to))
                .filter(|child| !matches!(child.node, Node::Leaf(ref v) if v.is_empty()))
                .collect(),
        }
    }

    pub fn remove_inline_links_to(&self, links_to: &dyn Fn(&Target) -> bool) -> Tree {
        let updated_node = match &self.node {
            Node::Leaf(inlines) => Node::Leaf(Self::remove_inline_links_to_rec(inlines, links_to)),
            Node::Section(step, inlines) => {
                Node::Section(*step, Self::remove_inline_links_to_rec(inlines, links_to))
            }
            Node::Item(checked, inlines) => Node::Item(
                *checked,
                Self::remove_inline_links_to_rec(inlines, links_to),
            ),
            Node::Table(table) => Node::Table(map_table_cells(table, |cell| {
                Self::remove_inline_links_to_rec(cell, links_to)
            })),
            _ => self.node.clone(),
        };

        Tree {
            id: self.id,
            line_range: self.line_range.clone(),
            node: updated_node,
            children: self
                .children
                .iter()
                .map(|child| child.remove_inline_links_to(links_to))
                .collect(),
        }
    }

    fn remove_inline_links_to_rec(
        inlines: &[Inline],
        links_to: &dyn Fn(&Target) -> bool,
    ) -> Vec<Inline> {
        inlines
            .iter()
            .flat_map(|inline| match inline {
                Inline::Reference(reference) if links_to(&reference.target) => {
                    match reference.reference_type {
                        ReferenceType::WikiLink => vec![Inline::Str(
                            reference
                                .display_url
                                .clone()
                                .unwrap_or_else(|| reference.target.unresolved_url()),
                        )],
                        _ => reference.inlines.clone(),
                    }
                }
                other => vec![Self::remove_inline_link_to(other, links_to)],
            })
            .collect()
    }

    fn remove_inline_link_to(inline: &Inline, links_to: &dyn Fn(&Target) -> bool) -> Inline {
        match inline {
            Inline::Link(url, title, link_type, nested) => Inline::Link(
                url.clone(),
                title.clone(),
                *link_type,
                Self::remove_inline_links_to_rec(nested, links_to),
            ),
            Inline::Emph(nested) => {
                Inline::Emph(Self::remove_inline_links_to_rec(nested, links_to))
            }
            Inline::Strong(nested) => {
                Inline::Strong(Self::remove_inline_links_to_rec(nested, links_to))
            }
            Inline::Strikeout(nested) => {
                Inline::Strikeout(Self::remove_inline_links_to_rec(nested, links_to))
            }
            Inline::Underline(nested) => {
                Inline::Underline(Self::remove_inline_links_to_rec(nested, links_to))
            }
            Inline::Superscript(nested) => {
                Inline::Superscript(Self::remove_inline_links_to_rec(nested, links_to))
            }
            Inline::Subscript(nested) => {
                Inline::Subscript(Self::remove_inline_links_to_rec(nested, links_to))
            }
            Inline::SmallCaps(nested) => {
                Inline::SmallCaps(Self::remove_inline_links_to_rec(nested, links_to))
            }
            _ => inline.clone(),
        }
    }

    pub fn annotate_references<F>(&self, parent_lookup: &F, parent_key: &str) -> Tree
    where
        F: Fn(&Target) -> Vec<(Key, String)>,
    {
        let _ = parent_key;
        match &self.node {
            Node::Reference(reference) => {
                let parents = parent_lookup(&reference.target);
                if parents.is_empty() {
                    self.clone()
                } else {
                    let mut inlines = vec![
                        Inline::Reference(reference.clone()),
                        Inline::Space,
                        Inline::Str("<-".to_string()),
                        Inline::Space,
                    ];
                    for (i, (p_key, p_title)) in parents.iter().enumerate() {
                        if i > 0 {
                            inlines.push(Inline::Str(",".to_string()));
                            inlines.push(Inline::Space);
                        }
                        inlines.push(Inline::Reference(Reference::to_key(p_key.clone(), p_title)));
                    }

                    Tree {
                        id: self.id,
                        line_range: self.line_range.clone(),
                        node: Node::Leaf(inlines),
                        children: vec![],
                    }
                }
            }
            _ => self.map_children(|child| child.annotate_references(parent_lookup, parent_key)),
        }
    }
}

pub fn neighbour_section_step(siblings: &[Tree], position: usize) -> u8 {
    siblings
        .get(position)
        .and_then(|tree| tree.section_step())
        .or_else(|| {
            siblings[..position.min(siblings.len())]
                .iter()
                .rev()
                .find_map(|tree| tree.section_step())
        })
        .or_else(|| {
            siblings
                .iter()
                .skip(position + 1)
                .find_map(|tree| tree.section_step())
        })
        .unwrap_or(1)
}

pub fn with_sections_step(trees: &[Tree], step: u8) -> Vec<Tree> {
    trees
        .iter()
        .map(|tree| tree.with_section_step(step))
        .collect()
}

pub fn colliding_footnote_renames(
    labels: &[String],
    reserved: &mut HashSet<String>,
) -> HashMap<String, String> {
    let own: HashSet<String> = labels
        .iter()
        .map(|label| footnote_label_key(label))
        .collect();
    let colliding: Vec<&String> = labels
        .iter()
        .filter(|label| reserved.contains(&footnote_label_key(label)))
        .collect();
    reserved.extend(own.iter().cloned());
    let mut renames = HashMap::new();
    for label in colliding {
        let renamed = (2..)
            .map(|n| format!("{}-{}", label, n))
            .find(|candidate| {
                let key = footnote_label_key(candidate);
                !reserved.contains(&key) && !own.contains(&key)
            })
            .expect("a free footnote label");
        reserved.insert(footnote_label_key(&renamed));
        renames.insert(footnote_label_key(label), renamed);
    }
    renames
}

fn map_table_cells<F>(table: &Table, map: F) -> Table
where
    F: Fn(&[Inline]) -> Vec<Inline>,
{
    Table {
        header: table.header.iter().map(|cell| map(cell)).collect_vec(),
        alignment: table.alignment.clone(),
        rows: table
            .rows
            .iter()
            .map(|row| row.iter().map(|cell| map(cell)).collect_vec())
            .collect_vec(),
    }
}

pub use super::tree_iter::TreeIter;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_generated_allocates_unique_ids() {
        let a = Tree::new_generated(Node::HorizontalRule(), vec![]);
        let b = Tree::new_generated(Node::HorizontalRule(), vec![]);
        assert_ne!(a.id, b.id);
        assert_eq!(a.line_range, None);
        assert_eq!(a.node, Node::HorizontalRule());
    }

    #[test]
    fn with_line_range_generated_keeps_range() {
        let a = Tree::new_generated(Node::HorizontalRule(), vec![]);
        let b = Tree::with_line_range_generated(Some(2..5), Node::HorizontalRule(), vec![]);
        assert_eq!(b.line_range, Some(2..5));
        assert_ne!(b.id, a.id);
    }

    #[test]
    fn with_new_ids_reallocates_all_ids_preserving_structure() {
        let child = Tree::new_generated(Node::Section(1, vec![]), vec![]);
        let parent = Tree::new_generated(Node::Quote(), vec![child]);
        let fresh = parent.with_new_ids();

        assert_ne!(fresh.id, parent.id);
        assert_ne!(fresh.children[0].id, parent.children[0].id);
        assert_eq!(fresh, parent);
    }

    #[test]
    fn test_is_section() {
        let section_node = Tree {
            id: 0,
            line_range: None,
            node: Node::Section(1, vec![]),
            children: vec![],
        };
        let non_section_node = Tree {
            id: 0,
            line_range: None,
            node: Node::Quote(),
            children: vec![],
        };

        assert!(section_node.is_section());
        assert!(!non_section_node.is_section());
    }

    #[test]
    fn test_is_list() {
        let bullet_list_node = Tree {
            id: 0,
            line_range: None,
            node: Node::BulletList(),
            children: vec![],
        };
        let ordered_list_node = Tree {
            id: 0,
            line_range: None,
            node: Node::OrderedList(1),
            children: vec![],
        };
        let non_list_node = Tree {
            id: 0,
            line_range: None,
            node: Node::Section(1, vec![]),
            children: vec![],
        };

        assert!(bullet_list_node.is_list());
        assert!(ordered_list_node.is_list());
        assert!(!non_list_node.is_list());
    }

    #[test]
    fn test_replace() {
        let replacer = Tree {
            id: 2,
            line_range: None,
            node: Node::Section(1, vec![]),
            children: vec![],
        };
        let root = Tree {
            id: 1,
            line_range: None,
            node: Node::Quote(),
            children: vec![Tree {
                id: 2,
                line_range: None,
                node: Node::BulletList(),
                children: vec![],
            }],
        };

        let result = root.replace(2, &replacer);

        assert_eq!(result.children[0], replacer);
    }

    #[test]
    fn test_update_node() {
        let inlines = vec![Inline::Str("Updated".to_string())];
        let root = Tree {
            id: 1,
            line_range: None,
            node: Node::Quote(),
            children: vec![Tree {
                id: 2,
                line_range: None,
                node: Node::Section(1, vec![Inline::Str("Old".to_string())]),
                children: vec![],
            }],
        };

        let result = root.update_node(2, &inlines);

        if let Node::Section(_, updated_inlines) = &result.children[0].node {
            assert_eq!(*updated_inlines, inlines);
        } else {
            panic!("The node was not updated properly");
        }
    }

    #[test]
    fn test_find() {
        let child_tree = Tree {
            id: 2,
            line_range: None,
            node: Node::Quote(),
            children: vec![],
        };
        let root = Tree {
            id: 1,
            line_range: None,
            node: Node::Section(1, vec![]),
            children: vec![child_tree.clone()],
        };

        let found_tree = root.find_id(2);
        assert_eq!(found_tree, Some(child_tree));
    }

    #[test]
    fn test_get() {
        let root = Tree {
            id: 1,
            line_range: None,
            node: Node::Section(1, vec![]),
            children: vec![Tree {
                id: 2,
                line_range: None,
                node: Node::Quote(),
                children: vec![],
            }],
        };

        let child = root.get(2);
        assert_eq!(child.id, 2);
        assert!(matches!(child.node, Node::Quote()));
    }

    #[cfg(test)]
    mod get_top_level_surrounding_list_id_tests {
        use super::*;

        #[test]
        fn test_with_list_containing_node() {
            let list_node = Tree {
                id: 1,
                line_range: None,
                node: Node::BulletList(),
                children: vec![Tree {
                    id: 2,
                    line_range: None,
                    node: Node::Quote(),
                    children: vec![],
                }],
            };

            assert_eq!(list_node.get_top_level_surrounding_list_id(2), Some(1));
        }

        #[test]
        fn test_with_no_list_containing_node() {
            let root = Tree {
                id: 1,
                line_range: None,
                node: Node::Section(1, vec![]),
                children: vec![Tree {
                    id: 2,
                    line_range: None,
                    node: Node::Quote(),
                    children: vec![Tree {
                        id: 3,
                        line_range: None,
                        node: Node::Leaf(vec![Inline::Str("Test".to_string())]),
                        children: vec![],
                    }],
                }],
            };

            assert_eq!(root.get_top_level_surrounding_list_id(3), None);
        }
    }
}
