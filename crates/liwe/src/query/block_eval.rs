use serde_yaml::{Mapping, Value};

use crate::format::block_source_text;
use crate::graph::{Graph, GraphContext};
use crate::model::config::{Format, FormatOptions, MarkdownOptions};
use crate::model::ids::alloc_node_id;
use crate::model::inline::{
    collect_comments, footnote_label_key, to_plain_text, without_comments, FootnoteLabels,
};
use crate::model::key_index::KeyIndex;
use crate::model::node::Node;
use crate::model::projector::Projector;
use crate::model::reference::{ReferenceType, Target as RefTarget};
use crate::model::tree::{Tree, TreeIter};
use crate::model::writer::{blocks_to_markdown_sparce, Block};
use crate::model::{Key, NodeId};
use crate::query::block::{BlockOp, BlockPredicate, BlockType, MatchesSource};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Header,
    Paragraph,
    List,
    Item,
    Code,
    Quote,
    Table,
    Ref,
    Hr,
    Html,
    Footnote,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Header => "header",
            Kind::Paragraph => "paragraph",
            Kind::List => "list",
            Kind::Item => "item",
            Kind::Code => "code",
            Kind::Quote => "quote",
            Kind::Table => "table",
            Kind::Ref => "ref",
            Kind::Hr => "hr",
            Kind::Html => "html",
            Kind::Footnote => "footnote",
        }
    }

    fn of(t: BlockType) -> Kind {
        match t {
            BlockType::Header => Kind::Header,
            BlockType::Paragraph => Kind::Paragraph,
            BlockType::Item => Kind::Item,
            BlockType::Code => Kind::Code,
            BlockType::Table => Kind::Table,
            BlockType::Ref => Kind::Ref,
            BlockType::Hr => Kind::Hr,
            BlockType::Html => Kind::Html,
        }
    }

    fn is_container(self) -> bool {
        matches!(
            self,
            Kind::Header | Kind::Item | Kind::List | Kind::Quote | Kind::Footnote
        )
    }
}

struct BlockInfo {
    id: Option<NodeId>,
    node: Node,
    parent: Option<usize>,
    children: Vec<usize>,
    kind: Kind,
    own_text: Option<String>,
    edit_text: Option<String>,
    comments: Vec<String>,
    header_level: u8,
    path: Vec<String>,
    ref_targets: Vec<Key>,
}

pub struct BlockIndex {
    blocks: Vec<BlockInfo>,
    roots: Vec<usize>,
    options: MarkdownOptions,
    format_options: FormatOptions,
    parent_dir: String,
    footnote_labels: FootnoteLabels,
}

struct ForestNode {
    idx: usize,
    children: Vec<ForestNode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub idx: usize,
    pub tree: bool,
}

impl BlockIndex {
    pub fn build(graph: &Graph, key: &Key) -> BlockIndex {
        let tree = graph.collect(key);
        BlockIndex::from_tree(
            &tree,
            graph.key_index(),
            graph.format_options(),
            key.parent(),
        )
    }

    pub fn from_tree(
        tree: &Tree,
        key_index: &KeyIndex,
        format_options: &FormatOptions,
        parent_dir: String,
    ) -> BlockIndex {
        let mut index = BlockIndex {
            blocks: Vec::new(),
            roots: Vec::new(),
            options: format_options.markdown_options(),
            format_options: format_options.clone(),
            parent_dir,
            footnote_labels: tree
                .footnote_definitions()
                .iter()
                .filter_map(|definition| definition.footnote_label().map(footnote_label_key))
                .collect(),
        };
        let mut owner = None;
        let mut leading = Vec::new();
        for child in &tree.children {
            if let Node::Comment(text) = &child.node {
                match owner {
                    Some(owner) => index.attach_comment(owner, text),
                    None => leading.push(text),
                }
                continue;
            }
            let i = index.add(child, key_index, None, 0, &[]);
            index.roots.push(i);
            for text in leading.drain(..) {
                index.attach_comment(i, text);
            }
            owner = Some(i);
        }
        index
    }

    pub fn options(&self) -> &MarkdownOptions {
        &self.options
    }

    pub fn parent_dir(&self) -> &str {
        &self.parent_dir
    }

    pub fn select(&self, pred: &BlockPredicate) -> Vec<usize> {
        let mask = self.eval(pred);
        (0..self.blocks.len()).filter(|i| mask[*i]).collect()
    }

    pub fn has_match(&self, pred: &BlockPredicate) -> bool {
        self.eval(pred).into_iter().any(|selected| selected)
    }

    pub fn coalesced_targets(&self, pred: &BlockPredicate) -> Vec<Target> {
        let mask = self.eval(pred);
        let subtree_roots = self.subtree_roots(pred);
        let whole: Vec<bool> = (0..self.blocks.len())
            .map(|i| {
                mask[i]
                    && (subtree_roots[i]
                        || (!self.blocks[i].children.is_empty()
                            && self.blocks[i].kind != Kind::Header))
            })
            .collect();
        (0..self.blocks.len())
            .filter(|&i| mask[i] && !self.has_ancestor_in(i, &whole))
            .map(|i| Target {
                idx: i,
                tree: whole[i],
            })
            .collect()
    }

    pub fn node_id(&self, i: usize) -> Option<NodeId> {
        self.blocks[i].id
    }

    pub fn parent(&self, i: usize) -> Option<usize> {
        self.blocks[i].parent
    }

    pub fn is_ancestor(&self, ancestor: usize, mut descendant: usize) -> bool {
        while let Some(p) = self.blocks[descendant].parent {
            if p == ancestor {
                return true;
            }
            descendant = p;
        }
        false
    }

    pub fn is_container(&self, i: usize) -> bool {
        self.blocks[i].kind.is_container()
    }

    pub fn is_header(&self, i: usize) -> bool {
        self.blocks[i].kind == Kind::Header
    }

    pub fn has_children(&self, i: usize) -> bool {
        !self.blocks[i].children.is_empty()
    }

    pub fn is_table(&self, i: usize) -> bool {
        self.blocks[i].kind == Kind::Table
    }

    pub fn is_item(&self, i: usize) -> bool {
        self.blocks[i].kind == Kind::Item
    }

    pub fn is_list(&self, i: usize) -> bool {
        self.blocks[i].kind == Kind::List
    }

    pub fn own_text(&self, i: usize) -> Option<&str> {
        self.blocks[i].own_text.as_deref()
    }

    pub fn edit_text(&self, i: usize) -> Option<&str> {
        self.blocks[i]
            .edit_text
            .as_deref()
            .or(self.blocks[i].own_text.as_deref())
    }

    pub fn footnote_labels_within(&self, i: usize) -> Vec<String> {
        let mut labels = Vec::new();
        if let Node::Footnote(label) = &self.blocks[i].node {
            labels.push(label.clone());
        }
        for &child in &self.blocks[i].children {
            labels.extend(self.footnote_labels_within(child));
        }
        labels
    }

    pub fn kind_name(&self, i: usize) -> &'static str {
        self.blocks[i].kind.name()
    }

    pub fn path(&self, i: usize) -> &[String] {
        &self.blocks[i].path
    }

    pub fn display_line(&self, i: usize) -> String {
        if let Some(text) = &self.blocks[i].own_text {
            if let Some(line) = text.lines().next() {
                return line.to_string();
            }
        }
        if let (Node::Reference(_), Some(key)) =
            (&self.blocks[i].node, self.blocks[i].ref_targets.first())
        {
            return key.to_string();
        }
        let mut mask = vec![false; self.blocks.len()];
        self.mark_subtree(i, &mut mask);
        let forest = self.forest(&[i], &mask);
        let blocks = self.render_forest(&forest);
        blocks_to_markdown_sparce(&blocks, &self.options)
            .lines()
            .next()
            .unwrap_or("")
            .to_string()
    }

    fn add(
        &mut self,
        tree: &Tree,
        key_index: &KeyIndex,
        parent: Option<usize>,
        level: u8,
        path: &[String],
    ) -> usize {
        let i = self.blocks.len();
        let header_level = match &tree.node {
            Node::Section(step, _) => level.saturating_add(*step),
            _ => level,
        };
        self.blocks.push(BlockInfo {
            id: Some(tree.id),
            node: tree.node.clone(),
            parent,
            children: Vec::new(),
            kind: kind_of(&tree.node),
            own_text: self.compute_own_text(&tree.node),
            edit_text: self.compute_inline_text(&tree.node, true),
            comments: own_comments(&tree.node)
                .iter()
                .map(|text| text.trim().to_string())
                .collect(),
            header_level,
            path: path.to_vec(),
            ref_targets: ref_targets(&tree.node)
                .iter()
                .map(|target| key_index.target_key(target))
                .collect(),
        });
        let (child_level, child_path) = match &tree.node {
            Node::Section(_, inlines) => {
                let mut p = path.to_vec();
                if parent.is_some() {
                    p.push(to_plain_text(inlines).trim().to_string());
                }
                (header_level, p)
            }
            Node::Quote() | Node::Footnote(_) | Node::BulletList() | Node::OrderedList(_) => {
                (0, path.to_vec())
            }
            _ => (level, path.to_vec()),
        };
        let mut owner = i;
        for child in &tree.children {
            if let Node::Comment(text) = &child.node {
                self.attach_comment(owner, text);
                continue;
            }
            let c = self.add(child, key_index, Some(i), child_level, &child_path);
            self.blocks[i].children.push(c);
            owner = c;
        }
        i
    }

    fn attach_comment(&mut self, owner: usize, raw: &str) {
        self.blocks[owner].comments.push(raw.trim().to_string());
    }

    fn compute_inline_text(&self, node: &Node, keep_comments: bool) -> Option<String> {
        let inlines = match node {
            Node::Section(_, inlines) | Node::Leaf(inlines) | Node::Item(_, inlines) => inlines,
            _ => return None,
        };
        let inlines = if keep_comments {
            inlines.clone()
        } else {
            without_comments(inlines)
        };
        Some(block_source_text(
            &Projector::resolve(
                &self.parent_dir,
                self.format_options.refs_path(),
                self.format_options.refs_extension(),
                self.format_options.format(),
                inlines,
            ),
            matches!(node, Node::Section(_, _)),
            &self.format_options,
            &self.footnote_labels,
        ))
    }

    fn compute_own_text(&self, node: &Node) -> Option<String> {
        match node {
            Node::Section(_, _) | Node::Leaf(_) | Node::Item(_, _) => {
                self.compute_inline_text(node, false)
            }
            Node::Raw(_, content) => Some(content.trim_matches('\n').to_string()),
            Node::Html(source) => Some(source.clone()),
            Node::Table(table) => {
                let block = Block::Table(
                    table
                        .header
                        .iter()
                        .map(|cell| {
                            Projector::resolve(
                                &self.parent_dir,
                                self.options.refs_path,
                                &self.options.refs_extension,
                                Format::Markdown,
                                without_comments(cell),
                            )
                        })
                        .collect(),
                    table.alignment.clone(),
                    table
                        .rows
                        .iter()
                        .map(|row| {
                            row.iter()
                                .map(|cell| {
                                    Projector::resolve(
                                        &self.parent_dir,
                                        self.options.refs_path,
                                        &self.options.refs_extension,
                                        Format::Markdown,
                                        without_comments(cell),
                                    )
                                })
                                .collect()
                        })
                        .collect(),
                );
                let rendered = block.to_markdown(&self.options);
                let lines: Vec<&str> = rendered
                    .lines()
                    .enumerate()
                    .filter(|(n, _)| *n != 1)
                    .map(|(_, line)| line)
                    .collect();
                Some(lines.join("\n"))
            }
            Node::Reference(reference)
                if reference.reference_type == ReferenceType::WikiLinkPiped =>
            {
                Some(reference.text())
            }
            _ => None,
        }
    }

    fn eval(&self, pred: &BlockPredicate) -> Vec<bool> {
        let mut acc = vec![true; self.blocks.len()];
        for op in &pred.0 {
            let set = self.eval_op(op);
            for (a, b) in acc.iter_mut().zip(set.iter()) {
                *a = *a && *b;
            }
        }
        acc
    }

    fn eval_op(&self, op: &BlockOp) -> Vec<bool> {
        match op {
            BlockOp::Text(m) => self.map_own_text(|text| m.matches(text)),
            BlockOp::Matches(r) => self.map_own_text(|text| r.is_match(text)),
            BlockOp::Within(p) => {
                let set = self.eval(p);
                self.blocks
                    .iter()
                    .enumerate()
                    .map(|(i, _)| set[i] && self.has_ancestor_in(i, &set))
                    .collect()
            }
            BlockOp::Contains(p) => {
                let set = self.eval(p);
                let mut out = vec![false; self.blocks.len()];
                for (i, selected) in set.iter().enumerate() {
                    if *selected {
                        let mut current = self.blocks[i].parent;
                        while let Some(a) = current {
                            out[a] = true;
                            current = self.blocks[a].parent;
                        }
                    }
                }
                out
            }
            BlockOp::Section(p) => self.subtrees(p, Kind::Header),
            BlockOp::Quote(p) => self.subtrees(p, Kind::Quote),
            BlockOp::Footnote(p) => self.subtrees(p, Kind::Footnote),
            BlockOp::List(p) => self.subtrees(p, Kind::List),
            BlockOp::Type(t, p) => {
                let set = self.eval(p);
                self.blocks
                    .iter()
                    .enumerate()
                    .map(|(i, b)| set[i] && b.kind == Kind::of(*t))
                    .collect()
            }
            BlockOp::References(key) => self
                .blocks
                .iter()
                .map(|b| b.ref_targets.contains(key))
                .collect(),
            BlockOp::Comment(p) => self
                .blocks
                .iter()
                .map(|b| b.comments.iter().any(|text| comment_matches(p, text)))
                .collect(),
            BlockOp::And(preds) => {
                let mut out = vec![true; self.blocks.len()];
                for p in preds {
                    let set = self.eval(p);
                    for (a, b) in out.iter_mut().zip(set.iter()) {
                        *a = *a && *b;
                    }
                }
                out
            }
            BlockOp::Or(preds) => {
                let mut out = vec![false; self.blocks.len()];
                for p in preds {
                    let set = self.eval(p);
                    for (a, b) in out.iter_mut().zip(set.iter()) {
                        *a = *a || *b;
                    }
                }
                out
            }
            BlockOp::Nor(preds) => {
                let mut out = vec![false; self.blocks.len()];
                for p in preds {
                    let set = self.eval(p);
                    for (a, b) in out.iter_mut().zip(set.iter()) {
                        *a = *a || *b;
                    }
                }
                out.iter().map(|b| !b).collect()
            }
        }
    }

    fn map_own_text(&self, f: impl Fn(&str) -> bool) -> Vec<bool> {
        self.blocks
            .iter()
            .map(|b| b.own_text.as_deref().map(&f).unwrap_or(false))
            .collect()
    }

    fn has_ancestor_in(&self, i: usize, set: &[bool]) -> bool {
        let mut current = self.blocks[i].parent;
        while let Some(a) = current {
            if set[a] {
                return true;
            }
            current = self.blocks[a].parent;
        }
        false
    }

    fn subtree_roots(&self, pred: &BlockPredicate) -> Vec<bool> {
        let mut out = vec![false; self.blocks.len()];
        self.mark_subtree_roots(pred, &mut out);
        out
    }

    fn mark_subtree_roots(&self, pred: &BlockPredicate, out: &mut [bool]) {
        for op in &pred.0 {
            let (root_pred, kind) = match op {
                BlockOp::Section(p) => (p, Kind::Header),
                BlockOp::Quote(p) => (p, Kind::Quote),
                BlockOp::Footnote(p) => (p, Kind::Footnote),
                BlockOp::List(p) => (p, Kind::List),
                BlockOp::And(preds) | BlockOp::Or(preds) => {
                    for p in preds {
                        self.mark_subtree_roots(p, out);
                    }
                    continue;
                }
                _ => continue,
            };
            for (i, selected) in self.eval(root_pred).iter().enumerate() {
                if *selected && self.blocks[i].kind == kind {
                    out[i] = true;
                }
            }
        }
    }

    fn subtrees(&self, root_pred: &BlockPredicate, kind: Kind) -> Vec<bool> {
        let roots = self.eval(root_pred);
        let mut out = vec![false; self.blocks.len()];
        for (i, selected) in roots.iter().enumerate() {
            if *selected && self.blocks[i].kind == kind {
                self.mark_subtree(i, &mut out);
            }
        }
        out
    }

    fn mark_subtree(&self, i: usize, out: &mut [bool]) {
        out[i] = true;
        for &c in &self.blocks[i].children {
            self.mark_subtree(c, out);
        }
    }

    fn forest(&self, ids: &[usize], selected: &[bool]) -> Vec<ForestNode> {
        let mut out = Vec::new();
        for &i in ids {
            if selected[i] {
                out.push(ForestNode {
                    idx: i,
                    children: self.forest(&self.blocks[i].children, selected),
                });
            } else {
                out.extend(self.forest(&self.blocks[i].children, selected));
            }
        }
        out
    }

    pub fn render_content(&self, pred: &BlockPredicate) -> String {
        let selected = self.eval(pred);
        let forest = self.forest(&self.roots, &selected);
        if forest.is_empty() {
            return String::new();
        }
        let blocks = self.render_forest(&forest);
        blocks_to_markdown_sparce(&blocks, &self.options)
    }

    fn render_forest(&self, nodes: &[ForestNode]) -> Vec<Block> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < nodes.len() {
            let info = &self.blocks[nodes[i].idx];
            if info.kind == Kind::Header {
                if let Node::Section(_, inlines) = &info.node {
                    out.push(Block::Header(
                        info.header_level,
                        Projector::resolve(
                            &self.parent_dir,
                            self.options.refs_path,
                            &self.options.refs_extension,
                            Format::Markdown,
                            inlines.clone(),
                        ),
                    ));
                }
                out.extend(self.render_forest(&nodes[i].children));
                i += 1;
            } else {
                let mut j = i;
                while j < nodes.len() && self.blocks[nodes[j].idx].kind != Kind::Header {
                    j += 1;
                }
                for tree in self.prune_children(&nodes[i..j], usize::MAX) {
                    out.extend(Projector::project(
                        TreeIter::new(&tree),
                        &self.parent_dir,
                        self.options.refs_path,
                        &self.options.refs_extension,
                        Format::Markdown,
                    ));
                }
                i = j;
            }
        }
        out
    }

    fn prune_children(&self, nodes: &[ForestNode], container: usize) -> Vec<Tree> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < nodes.len() {
            let info = &self.blocks[nodes[i].idx];
            if info.kind == Kind::Item && info.parent != Some(container) {
                let list = info.parent.expect("item has a parent list");
                let mut items = Vec::new();
                while i < nodes.len() && self.blocks[nodes[i].idx].parent == Some(list) {
                    items.push(self.prune_tree(&nodes[i]));
                    i += 1;
                }
                out.push(Tree {
                    id: self.blocks[list].id.unwrap_or_else(alloc_node_id),
                    line_range: None,
                    node: self.blocks[list].node.clone(),
                    children: items,
                });
            } else {
                out.push(self.prune_tree(&nodes[i]));
                i += 1;
            }
        }
        out
    }

    fn prune_tree(&self, node: &ForestNode) -> Tree {
        Tree {
            id: self.blocks[node.idx].id.unwrap_or_else(alloc_node_id),
            line_range: None,
            node: self.blocks[node.idx].node.clone(),
            children: self.prune_children(&node.children, node.idx),
        }
    }

    pub fn blocks_entries(&self, pred: &BlockPredicate) -> Vec<Mapping> {
        let selected = self.eval(pred);
        self.blocks
            .iter()
            .enumerate()
            .filter(|(i, _)| selected[*i])
            .map(|(_, b)| {
                let mut entry = Mapping::new();
                entry.insert(
                    Value::String("type".to_string()),
                    Value::String(b.kind.name().to_string()),
                );
                entry.insert(Value::String("path".to_string()), path_value(&b.path));
                if let (Node::Reference(_), Some(key)) = (&b.node, b.ref_targets.first()) {
                    entry.insert(
                        Value::String("target".to_string()),
                        Value::String(key.to_string()),
                    );
                }
                entry.insert(
                    Value::String("text".to_string()),
                    Value::String(b.own_text.clone().unwrap_or_default()),
                );
                entry
            })
            .collect()
    }

    pub fn matches_entries(&self, source: &MatchesSource) -> Vec<Mapping> {
        let scope = self.eval(&source.scope);
        let mut out = Vec::new();
        for (i, b) in self.blocks.iter().enumerate() {
            if !scope[i] {
                continue;
            }
            let Some(text) = &b.own_text else {
                continue;
            };
            for line in text.lines() {
                if source.pattern.is_match(line) {
                    let mut entry = Mapping::new();
                    entry.insert(Value::String("path".to_string()), path_value(&b.path));
                    entry.insert(
                        Value::String("text".to_string()),
                        Value::String(line.to_string()),
                    );
                    out.push(entry);
                }
            }
        }
        out
    }
}

fn own_comments(node: &Node) -> Vec<String> {
    match node {
        Node::Section(_, inlines) | Node::Leaf(inlines) | Node::Item(_, inlines) => {
            collect_comments(inlines)
        }
        Node::Reference(reference) => reference.comments.clone(),
        Node::Table(table) => table
            .header
            .iter()
            .chain(table.rows.iter().flatten())
            .flat_map(collect_comments)
            .collect(),
        _ => Vec::new(),
    }
}

fn comment_matches(pred: &BlockPredicate, text: &str) -> bool {
    pred.0.iter().all(|op| match op {
        BlockOp::Text(m) => m.matches(text),
        BlockOp::Matches(r) => r.is_match(text),
        BlockOp::And(preds) => preds.iter().all(|p| comment_matches(p, text)),
        BlockOp::Or(preds) => preds.iter().any(|p| comment_matches(p, text)),
        BlockOp::Nor(preds) => !preds.iter().any(|p| comment_matches(p, text)),
        _ => false,
    })
}

fn kind_of(node: &Node) -> Kind {
    match node {
        Node::Section(_, _) => Kind::Header,
        Node::Item(_, _) => Kind::Item,
        Node::Leaf(_) => Kind::Paragraph,
        Node::Raw(_, _) => Kind::Code,
        Node::Quote() => Kind::Quote,
        Node::Footnote(_) => Kind::Footnote,
        Node::BulletList() | Node::OrderedList(_) => Kind::List,
        Node::Table(_) => Kind::Table,
        Node::Reference(_) => Kind::Ref,
        Node::HorizontalRule() => Kind::Hr,
        Node::Html(_) => Kind::Html,
        Node::Document(_, _) => Kind::Paragraph,
        Node::Comment(_) => unreachable!("comment nodes are attached to their owner block"),
    }
}

fn ref_targets(node: &Node) -> Vec<RefTarget> {
    match node {
        Node::Reference(reference) => vec![reference.target.clone()],
        Node::Section(_, inlines) | Node::Leaf(inlines) | Node::Item(_, inlines) => {
            inlines.iter().flat_map(|i| i.targets()).collect()
        }
        Node::Table(table) => table
            .header
            .iter()
            .chain(table.rows.iter().flatten())
            .flatten()
            .flat_map(|i| i.targets())
            .collect(),
        _ => Vec::new(),
    }
}

fn path_value(path: &[String]) -> Value {
    Value::Sequence(path.iter().map(|p| Value::String(p.clone())).collect())
}
