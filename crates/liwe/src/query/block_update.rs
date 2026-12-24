use std::collections::{HashMap, HashSet};

use crate::graph::{Graph, GraphContext};
use crate::model::config::FormatOptions;
use crate::model::ids::alloc_node_id;
use crate::model::inline::{
    Inline, footnote_label_key, is_comment_placeholder, placeholders_to_comments, text_to_inlines,
};
use crate::model::node::Node;
use crate::model::tree::{Tree, neighbour_section_step, with_sections_step};
use crate::model::{Key, NodeId};
use crate::operations::{ParsedFragment, defined_footnote_labels, parse_fragment_in_page};
use crate::query::block::BlockPredicate;
use crate::query::block_eval::{BlockIndex, Target};
use crate::query::document::{BlockUpdate, BlockUpdateOp, Expect};

#[derive(Debug, Clone, PartialEq)]
pub struct BlockRef {
    pub key: String,
    pub path: Vec<String>,
    pub line: String,
}

impl std::fmt::Display for BlockRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "  {}", self.key)?;
        for element in &self.path {
            write!(f, " › {}", element)?;
        }
        write!(f, " › \"{}\"", self.line)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DocRef {
    pub key: String,
    pub title: String,
}

impl std::fmt::Display for DocRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "  {} › {}", self.key, self.title)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    AppendNonContainer {
        blocks: Vec<BlockRef>,
    },
    ReplaceTextNoText {
        blocks: Vec<BlockRef>,
    },
    FragmentNotList {
        op: &'static str,
        blocks: Vec<BlockRef>,
    },
    ReplaceTextAnchor {
        blocks: Vec<BlockRef>,
    },
    ReplaceTextShape {
        blocks: Vec<BlockRef>,
    },
    PayloadFrontmatter {
        op: &'static str,
        blocks: Vec<BlockRef>,
    },
    FootnoteLabelTaken {
        op: &'static str,
        labels: Vec<String>,
        blocks: Vec<BlockRef>,
    },
    Overlap {
        op_a: &'static str,
        op_b: &'static str,
        block: BlockRef,
    },
    Expect {
        op: &'static str,
        expected: Expect,
        actual: usize,
        blocks: Vec<BlockRef>,
    },
    ExpectDocuments {
        op: &'static str,
        expected: Expect,
        actual: usize,
        documents: Vec<DocRef>,
    },
    SearchIndexMissing,
    UnparsedFrontmatter {
        documents: Vec<DocRef>,
    },
}

fn blocks_str(blocks: &[BlockRef]) -> String {
    blocks
        .iter()
        .map(|block| block.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn docs_str(documents: &[DocRef]) -> String {
    documents
        .iter()
        .map(|doc| doc.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn fmt_expect(expected: &Expect, unit: &str) -> String {
    let count = |n: u64| {
        if n == 1 {
            format!("1 {}", unit)
        } else {
            format!("{} {}s", n, unit)
        }
    };
    match expected {
        Expect::Exactly(n) => count(*n),
        Expect::Range {
            min: Some(min),
            max: Some(max),
        } => format!("between {} and {} {}s", min, max, unit),
        Expect::Range {
            min: Some(min),
            max: None,
        } => format!("at least {}", count(*min)),
        Expect::Range {
            min: None,
            max: Some(max),
        } => format!("at most {}", count(*max)),
        Expect::Range {
            min: None,
            max: None,
        } => format!("any number of {}s", unit),
    }
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvalError::AppendNonContainer { blocks } => write!(
                f,
                "$append target is not a container (header, item, list, quote, or footnote)\n{}",
                blocks_str(blocks)
            ),
            EvalError::ReplaceTextNoText { blocks } => write!(
                f,
                "$replaceText target has no editable own text\n{}",
                blocks_str(blocks)
            ),
            EvalError::FragmentNotList { op, blocks } => write!(
                f,
                "{} content must be a single list to attach here\n{}",
                op,
                blocks_str(blocks)
            ),
            EvalError::ReplaceTextAnchor { blocks } => write!(
                f,
                "$replaceText 'from' must occur exactly once in the selected block\n{}",
                blocks_str(blocks)
            ),
            EvalError::ReplaceTextShape { blocks } => write!(
                f,
                "$replaceText result must stay a single block of the same kind\n{}\n\
                 hint: use $replace to change the block, $insertAfter to add blocks, \
                 or $delete to remove it",
                blocks_str(blocks)
            ),
            EvalError::PayloadFrontmatter { op, blocks } => write!(
                f,
                "{} content cannot carry frontmatter\n{}\n\
                 hint: change frontmatter fields with $set",
                op,
                blocks_str(blocks)
            ),
            EvalError::FootnoteLabelTaken { op, labels, blocks } => write!(
                f,
                "{} content defines {} already defined in the document or by this update\n{}\n\
                 hint: use another label, or $replace the existing definition",
                op,
                labels
                    .iter()
                    .map(|label| format!("[^{}]", label))
                    .collect::<Vec<_>>()
                    .join(", "),
                blocks_str(blocks)
            ),
            EvalError::Overlap { op_a, op_b, block } => write!(
                f,
                "overlapping selections: {} and {} both touch\n{}\n\
                 hint: block operator extents must be disjoint",
                op_a, op_b, block
            ),
            EvalError::Expect {
                op,
                expected,
                actual,
                blocks,
            } => write!(
                f,
                "{} expects {}, selected {}\n{}\n\
                 hint: narrow with $within or $matches, or raise expect",
                op,
                fmt_expect(expected, "block"),
                actual,
                blocks_str(blocks)
            ),
            EvalError::ExpectDocuments {
                op,
                expected,
                actual,
                documents,
            } => {
                writeln!(
                    f,
                    "{} expects {}, matched {}",
                    op,
                    fmt_expect(expected, "document"),
                    actual
                )?;
                if !documents.is_empty() {
                    writeln!(f, "{}", docs_str(documents))?;
                }
                write!(f, "hint: adjust the filter or raise expect")
            }
            EvalError::UnparsedFrontmatter { documents } => write!(
                f,
                "frontmatter could not be parsed, fix it before changing its fields\n{}",
                docs_str(documents)
            ),
            EvalError::SearchIndexMissing => write!(
                f,
                "'search' requires the search-indexed graph, which is not built for this command"
            ),
        }
    }
}

impl std::error::Error for EvalError {}

enum PayloadError {
    Frontmatter,
    FootnoteTaken(Vec<String>),
}

enum ReplaceTextError {
    NoText,
    Anchor,
}

enum Action {
    Delete,
    Dissolve,
    Replace(Vec<Tree>),
    RetitleHeader {
        inlines: Vec<Inline>,
        prepend: Vec<Tree>,
    },
    DissolveReplace(Vec<Tree>),
    InsertBefore(Vec<Tree>),
    InsertAfter(Vec<Tree>),
    InsertFirstChild(Vec<Tree>),
    Append(Vec<Tree>),
    SetInlines(Vec<Inline>),
    SetRefText(String),
    SetRawContent(String),
}

struct DocCtx {
    key: Key,
    tree: Tree,
    index: BlockIndex,
    format_options: FormatOptions,
    footnote_labels: Vec<String>,
}

impl DocCtx {
    fn new(graph: &Graph, key: &Key) -> DocCtx {
        let tree = graph.collect(key);
        let index = BlockIndex::from_tree(
            &tree,
            graph.key_index(),
            graph.format_options(),
            key.parent(),
        );
        let footnote_labels = defined_footnote_labels(&tree);
        DocCtx {
            key: key.clone(),
            tree,
            index,
            format_options: graph.format_options().clone(),
            footnote_labels,
        }
    }

    fn parse(&self, content: &str) -> ParsedFragment {
        parse_fragment_in_page(
            &self.format_options,
            self.index.parent_dir(),
            content,
            &self.footnote_labels,
        )
    }

    fn parse_payload(
        &self,
        content: &str,
        i: usize,
        replacing: bool,
        introduced: &mut HashSet<String>,
    ) -> Result<Vec<Tree>, PayloadError> {
        let parsed = self.parse(content);
        if parsed.has_frontmatter {
            return Err(PayloadError::Frontmatter);
        }
        let replaced: HashSet<String> = if replacing {
            self.index
                .footnote_labels_within(i)
                .iter()
                .map(|label| footnote_label_key(label))
                .collect()
        } else {
            HashSet::new()
        };
        let reserved: HashSet<String> = self
            .footnote_labels
            .iter()
            .map(|label| footnote_label_key(label))
            .filter(|key| !replaced.contains(key))
            .chain(introduced.iter().cloned())
            .collect();
        let defined = defined_footnote_labels(&parsed.tree);
        let taken: Vec<String> = defined
            .iter()
            .filter(|label| reserved.contains(&footnote_label_key(label)))
            .cloned()
            .collect();
        if !taken.is_empty() {
            return Err(PayloadError::FootnoteTaken(taken));
        }
        introduced.extend(defined.iter().map(|label| footnote_label_key(label)));
        Ok(fragment_blocks(parsed.tree))
    }

    fn replace_block_text(
        &self,
        i: usize,
        from: Option<&str>,
        to: &str,
    ) -> Result<String, ReplaceTextError> {
        let text = self.index.edit_text(i).ok_or(ReplaceTextError::NoText)?;
        let (visible, origin) = visible_text(text);
        let (start, end) = match from {
            Some(from) => {
                if from.is_empty() || visible.matches(from).count() != 1 {
                    return Err(ReplaceTextError::Anchor);
                }
                let at = visible.find(from).ok_or(ReplaceTextError::Anchor)?;
                (origin[at], origin[at + from.len() - 1] + 1)
            }
            None => (0, text.len()),
        };
        let kept: Vec<char> = text[start..end]
            .chars()
            .filter(|ch| is_comment_placeholder(*ch))
            .collect();
        let mut replacement = to.to_string();
        for placeholder in kept {
            if !replacement.is_empty() && !replacement.ends_with(' ') {
                replacement.push(' ');
            }
            replacement.push(placeholder);
        }
        Ok(format!("{}{}{}", &text[..start], replacement, &text[end..]))
    }

    fn parse_block_text(&self, i: usize, text: &str) -> Option<Vec<Inline>> {
        let inlines = self.parse_block_inlines(i, text)?;
        Some(placeholders_to_comments(
            &inlines,
            self.index.edit_comments(i),
        ))
    }

    fn parse_block_inlines(&self, i: usize, text: &str) -> Option<Vec<Inline>> {
        let kind = self.index.kind_name(i);
        let content = match kind {
            "header" => format!("# {}", text),
            "item" => format!("- {}", text),
            _ => text.to_string(),
        };
        let blocks = fragment_blocks(self.parse(&content).tree);
        let [block] = blocks.as_slice() else {
            return None;
        };
        match (kind, &block.node, block.children.as_slice()) {
            ("header", Node::Section(_, inlines), []) => Some(inlines.clone()),
            ("paragraph", Node::Leaf(inlines), []) => Some(inlines.clone()),
            ("item", Node::BulletList(), [item]) if item.children.is_empty() => match &item.node {
                Node::Item(None, inlines) => Some(inlines.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    fn block_ref(&self, i: usize) -> BlockRef {
        BlockRef {
            key: self.key.to_string(),
            path: self.index.path(i).to_vec(),
            line: self.index.display_line(i),
        }
    }
}

fn acted_targets(index: &BlockIndex, op: &BlockUpdateOp, selector: &BlockPredicate) -> Vec<Target> {
    match op {
        BlockUpdateOp::ReplaceText { .. } => index
            .select(selector)
            .into_iter()
            .map(|idx| Target { idx, tree: false })
            .collect(),
        _ => index.coalesced_targets(selector),
    }
}

pub fn plan_and_apply(
    graph: &Graph,
    keys: &[Key],
    ops: &[BlockUpdate],
) -> Result<HashMap<Key, Tree>, EvalError> {
    let docs: Vec<DocCtx> = keys.iter().map(|key| DocCtx::new(graph, key)).collect();

    let mut edits: Vec<HashMap<NodeId, Action>> = docs.iter().map(|_| HashMap::new()).collect();
    let mut acted: Vec<Vec<Vec<Target>>> = docs
        .iter()
        .map(|_| ops.iter().map(|_| Vec::new()).collect())
        .collect();

    let mut append_non_container: Vec<BlockRef> = Vec::new();
    let mut replacetext_no_text: Vec<BlockRef> = Vec::new();
    let mut fragment_not_list: Vec<(&'static str, BlockRef)> = Vec::new();
    let mut anchor_fail: Vec<BlockRef> = Vec::new();
    let mut replacetext_shape: Vec<BlockRef> = Vec::new();
    let mut payload_frontmatter: Vec<(&'static str, BlockRef)> = Vec::new();
    let mut footnote_taken: Vec<(&'static str, Vec<String>, BlockRef)> = Vec::new();
    let mut introduced: Vec<HashSet<String>> = docs.iter().map(|_| HashSet::new()).collect();

    for (d, doc) in docs.iter().enumerate() {
        for (o, bu) in ops.iter().enumerate() {
            let targets = acted_targets(&doc.index, &bu.op, &bu.selector);
            acted[d][o] = targets.clone();

            for target in &targets {
                let i = target.idx;
                let Some(id) = doc.index.node_id(i) else {
                    continue;
                };
                let node_header = doc.index.is_header(i) && !target.tree;
                let has_children = doc.index.has_children(i);
                if matches!(bu.op, BlockUpdateOp::Append { .. }) && !doc.index.is_container(i) {
                    append_non_container.push(doc.block_ref(i));
                    continue;
                }
                let payload = match &bu.op {
                    BlockUpdateOp::Replace { content }
                    | BlockUpdateOp::InsertBefore { content }
                    | BlockUpdateOp::InsertAfter { content }
                    | BlockUpdateOp::Append { content } => {
                        let replacing = matches!(bu.op, BlockUpdateOp::Replace { .. })
                            && !(node_header && has_children);
                        match doc.parse_payload(content, i, replacing, &mut introduced[d]) {
                            Ok(frag) => frag,
                            Err(PayloadError::Frontmatter) => {
                                payload_frontmatter.push((bu.op.name(), doc.block_ref(i)));
                                continue;
                            }
                            Err(PayloadError::FootnoteTaken(labels)) => {
                                footnote_taken.push((bu.op.name(), labels, doc.block_ref(i)));
                                continue;
                            }
                        }
                    }
                    _ => Vec::new(),
                };
                match &bu.op {
                    BlockUpdateOp::Delete => {
                        if node_header && has_children {
                            edits[d].insert(id, Action::Dissolve);
                        } else {
                            edits[d].insert(id, Action::Delete);
                        }
                    }
                    BlockUpdateOp::ReplaceText { from, to } => {
                        if doc.index.is_table(i) {
                            replacetext_no_text.push(doc.block_ref(i));
                            continue;
                        }
                        let replaced = match doc.replace_block_text(i, from.as_deref(), to) {
                            Ok(replaced) => replaced,
                            Err(ReplaceTextError::NoText) => {
                                replacetext_no_text.push(doc.block_ref(i));
                                continue;
                            }
                            Err(ReplaceTextError::Anchor) => {
                                anchor_fail.push(doc.block_ref(i));
                                continue;
                            }
                        };
                        let action = match doc.index.kind_name(i) {
                            "ref" => Action::SetRefText(replaced),
                            "code" | "html" => Action::SetRawContent(replaced),
                            _ => match doc.parse_block_text(i, &replaced) {
                                Some(inlines) => Action::SetInlines(inlines),
                                None => {
                                    replacetext_shape.push(doc.block_ref(i));
                                    continue;
                                }
                            },
                        };
                        edits[d].insert(id, action);
                    }
                    BlockUpdateOp::Replace { .. } => {
                        if node_header && has_children {
                            let action = match section_retitle(&payload) {
                                Some((inlines, prepend)) => {
                                    Action::RetitleHeader { inlines, prepend }
                                }
                                None => Action::DissolveReplace(payload),
                            };
                            edits[d].insert(id, action);
                        } else {
                            match list_fragment(payload, doc.index.is_item(i)) {
                                Some(frag) => {
                                    edits[d].insert(id, Action::Replace(frag));
                                }
                                None => fragment_not_list.push(("$replace", doc.block_ref(i))),
                            }
                        }
                    }
                    BlockUpdateOp::InsertBefore { .. } => {
                        match list_fragment(payload, doc.index.is_item(i)) {
                            Some(frag) => {
                                edits[d].insert(id, Action::InsertBefore(frag));
                            }
                            None => fragment_not_list.push(("$insertBefore", doc.block_ref(i))),
                        }
                    }
                    BlockUpdateOp::InsertAfter { .. } => {
                        if node_header {
                            edits[d].insert(id, Action::InsertFirstChild(payload));
                        } else {
                            match list_fragment(payload, doc.index.is_item(i)) {
                                Some(frag) => {
                                    edits[d].insert(id, Action::InsertAfter(frag));
                                }
                                None => fragment_not_list.push(("$insertAfter", doc.block_ref(i))),
                            }
                        }
                    }
                    BlockUpdateOp::Append { .. } => {
                        match list_fragment(payload, doc.index.is_list(i)) {
                            Some(frag) => {
                                edits[d].insert(id, Action::Append(frag));
                            }
                            None => fragment_not_list.push(("$append", doc.block_ref(i))),
                        }
                    }
                }
            }
        }
    }

    if !append_non_container.is_empty() {
        return Err(EvalError::AppendNonContainer {
            blocks: append_non_container,
        });
    }
    if !replacetext_no_text.is_empty() {
        return Err(EvalError::ReplaceTextNoText {
            blocks: replacetext_no_text,
        });
    }
    if let Some((op, _)) = fragment_not_list.first() {
        let op = *op;
        let blocks = fragment_not_list
            .into_iter()
            .filter(|(name, _)| *name == op)
            .map(|(_, b)| b)
            .collect();
        return Err(EvalError::FragmentNotList { op, blocks });
    }
    if !anchor_fail.is_empty() {
        return Err(EvalError::ReplaceTextAnchor {
            blocks: anchor_fail,
        });
    }
    if !replacetext_shape.is_empty() {
        return Err(EvalError::ReplaceTextShape {
            blocks: replacetext_shape,
        });
    }
    if let Some((op, _)) = payload_frontmatter.first() {
        let op = *op;
        let blocks = payload_frontmatter
            .into_iter()
            .filter(|(name, _)| *name == op)
            .map(|(_, b)| b)
            .collect();
        return Err(EvalError::PayloadFrontmatter { op, blocks });
    }
    if let Some((op, _, _)) = footnote_taken.first() {
        let op = *op;
        let mut labels: Vec<String> = Vec::new();
        let mut blocks = Vec::new();
        for (_, taken, block) in footnote_taken
            .into_iter()
            .filter(|(name, _, _)| *name == op)
        {
            for label in taken {
                if !labels.contains(&label) {
                    labels.push(label);
                }
            }
            blocks.push(block);
        }
        return Err(EvalError::FootnoteLabelTaken { op, labels, blocks });
    }

    check_disjoint(&docs, &acted, ops)?;
    check_expect(&docs, &acted, ops)?;

    let mut out = HashMap::new();
    for (d, doc) in docs.into_iter().enumerate() {
        if !edits[d].is_empty() {
            out.insert(doc.key, apply_edits(&doc.tree, &edits[d]));
        }
    }
    Ok(out)
}

fn check_disjoint(
    docs: &[DocCtx],
    acted: &[Vec<Vec<Target>>],
    ops: &[BlockUpdate],
) -> Result<(), EvalError> {
    for (d, doc) in docs.iter().enumerate() {
        for a in 0..ops.len() {
            for b in (a + 1)..ops.len() {
                for ta in &acted[d][a] {
                    for tb in &acted[d][b] {
                        if extents_overlap(doc, ta, tb) {
                            return Err(EvalError::Overlap {
                                op_a: ops[a].op.name(),
                                op_b: ops[b].op.name(),
                                block: doc.block_ref(ta.idx),
                            });
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn extents_overlap(doc: &DocCtx, a: &Target, b: &Target) -> bool {
    if a.idx == b.idx {
        return true;
    }
    if a.tree && doc.index.is_ancestor(a.idx, b.idx) {
        return true;
    }
    if b.tree && doc.index.is_ancestor(b.idx, a.idx) {
        return true;
    }
    false
}

fn check_expect(
    docs: &[DocCtx],
    acted: &[Vec<Vec<Target>>],
    ops: &[BlockUpdate],
) -> Result<(), EvalError> {
    for (o, bu) in ops.iter().enumerate() {
        let Some(expected) = bu.expect else {
            continue;
        };
        let actual: usize = (0..docs.len()).map(|d| acted[d][o].len()).sum();
        if !expected.satisfied_by(actual as u64) {
            let blocks = docs
                .iter()
                .enumerate()
                .flat_map(|(d, doc)| acted[d][o].iter().map(move |t| doc.block_ref(t.idx)))
                .collect();
            return Err(EvalError::Expect {
                op: bu.op.name(),
                expected,
                actual,
                blocks,
            });
        }
    }
    Ok(())
}

pub fn check_document_expect(
    op: &'static str,
    expected: Option<Expect>,
    documents: &[DocRef],
) -> Result<(), EvalError> {
    let Some(expected) = expected else {
        return Ok(());
    };
    let actual = documents.len();
    if !expected.satisfied_by(actual as u64) {
        return Err(EvalError::ExpectDocuments {
            op,
            expected,
            actual,
            documents: documents.to_vec(),
        });
    }
    Ok(())
}

fn visible_text(text: &str) -> (String, Vec<usize>) {
    let mut visible = String::new();
    let mut origin = Vec::new();
    let mut after_placeholder = false;
    for (offset, ch) in text.char_indices() {
        if is_comment_placeholder(ch) {
            after_placeholder = true;
            continue;
        }
        if after_placeholder && ch == ' ' && (visible.is_empty() || visible.ends_with(' ')) {
            after_placeholder = false;
            continue;
        }
        after_placeholder = false;
        visible.push(ch);
        origin.extend((0..ch.len_utf8()).map(|k| offset + k));
    }
    if after_placeholder {
        while visible.ends_with(' ') {
            visible.pop();
            origin.pop();
        }
    }
    (visible, origin)
}

fn list_fragment(blocks: Vec<Tree>, list_mode: bool) -> Option<Vec<Tree>> {
    if list_mode {
        as_single_list(&blocks)
    } else {
        Some(blocks)
    }
}

fn as_single_list(blocks: &[Tree]) -> Option<Vec<Tree>> {
    match blocks {
        [only] if matches!(only.node, Node::BulletList() | Node::OrderedList(_)) => {
            Some(only.children.clone())
        }
        _ => None,
    }
}

fn section_retitle(blocks: &[Tree]) -> Option<(Vec<Inline>, Vec<Tree>)> {
    match blocks {
        [only] => match &only.node {
            Node::Section(_, inlines) => Some((inlines.clone(), only.children.clone())),
            _ => None,
        },
        _ => None,
    }
}

fn fragment_blocks(tree: Tree) -> Vec<Tree> {
    tree.children.into_iter().map(strip_ids).collect()
}

fn strip_ids(tree: Tree) -> Tree {
    Tree {
        id: alloc_node_id(),
        line_range: None,
        node: tree.node,
        children: tree.children.into_iter().map(strip_ids).collect(),
    }
}

fn apply_edits(tree: &Tree, edits: &HashMap<NodeId, Action>) -> Tree {
    apply_edits_within(tree, edits, tree.is_footnote())
}

fn fragment_within(frag: &[Tree], inside_footnote: bool) -> Vec<Tree> {
    if inside_footnote {
        frag.iter().map(Tree::references_to_leaves).collect()
    } else {
        frag.to_vec()
    }
}

fn apply_edits_within(tree: &Tree, edits: &HashMap<NodeId, Action>, inside_footnote: bool) -> Tree {
    let mut children = Vec::new();
    for (position, child) in tree.children.iter().enumerate() {
        let action = edits.get(&child.id);
        let placed =
            |frag: &[Tree]| placed_fragment(frag, &tree.children, position, inside_footnote);
        let child_inside = inside_footnote || child.is_footnote();
        match action {
            Some(Action::Delete) => {}
            Some(Action::Dissolve) => {
                let updated = apply_edits_within(child, edits, child_inside);
                children.extend(promoted_children(child, updated));
            }
            Some(Action::Replace(frag)) => children.extend(placed(frag)),
            Some(Action::RetitleHeader { inlines, prepend }) => {
                let mut updated = apply_edits_within(child, edits, child_inside);
                updated.node = with_inlines(&updated.node, inlines.clone());
                let mut new_children = fragment_within(prepend, child_inside);
                new_children.extend(updated.children);
                updated.children = new_children;
                children.push(updated);
            }
            Some(Action::DissolveReplace(frag)) => {
                let updated = apply_edits_within(child, edits, child_inside);
                children.extend(placed(frag));
                children.extend(promoted_children(child, updated));
            }
            Some(Action::InsertBefore(frag)) => {
                children.extend(placed(frag));
                children.push(apply_edits_within(child, edits, child_inside));
            }
            Some(Action::InsertAfter(frag)) => {
                children.push(apply_edits_within(child, edits, child_inside));
                children.extend(placed(frag));
            }
            Some(Action::InsertFirstChild(frag)) => {
                let mut updated = apply_edits_within(child, edits, child_inside);
                let mut new_children = placed_fragment(frag, &updated.children, 0, child_inside);
                new_children.extend(updated.children);
                updated.children = new_children;
                children.push(updated);
            }
            Some(Action::Append(frag)) => {
                let mut updated = apply_edits_within(child, edits, child_inside);
                let appended = placed_fragment(
                    frag,
                    &updated.children,
                    updated.children.len(),
                    child_inside,
                );
                updated.children.extend(appended);
                children.push(updated);
            }
            Some(Action::SetInlines(inlines)) => {
                let mut updated = apply_edits_within(child, edits, child_inside);
                updated.node = with_inlines(&updated.node, inlines.clone());
                children.push(updated);
            }
            Some(Action::SetRefText(text)) => {
                let mut updated = apply_edits_within(child, edits, child_inside);
                updated.node = with_ref_text(&updated.node, text.clone());
                children.push(updated);
            }
            Some(Action::SetRawContent(content)) => {
                let mut updated = apply_edits_within(child, edits, child_inside);
                updated.node = with_raw_content(&updated.node, content.clone());
                children.push(updated);
            }
            None => {
                let updated = apply_edits_within(child, edits, child_inside);
                if !(updated.is_list() && updated.children.is_empty()) {
                    children.push(updated);
                }
            }
        }
    }
    Tree {
        id: tree.id,
        line_range: tree.line_range.clone(),
        node: tree.node.clone(),
        children,
    }
}

fn placed_fragment(
    frag: &[Tree],
    siblings: &[Tree],
    position: usize,
    inside_footnote: bool,
) -> Vec<Tree> {
    fragment_within(
        &with_sections_step(frag, neighbour_section_step(siblings, position)),
        inside_footnote,
    )
}

fn promoted_children(dissolved: &Tree, updated: Tree) -> Vec<Tree> {
    with_sections_step(&updated.children, dissolved.section_step().unwrap_or(1))
}

fn with_inlines(node: &Node, inlines: Vec<Inline>) -> Node {
    match node {
        Node::Section(step, _) => Node::Section(*step, inlines),
        Node::Leaf(_) => Node::Leaf(inlines),
        Node::Item(checked, _) => Node::Item(*checked, inlines),
        other => other.clone(),
    }
}

fn with_ref_text(node: &Node, text: String) -> Node {
    match node {
        Node::Reference(reference) => {
            let mut updated = reference.clone();
            updated.inlines = text_to_inlines(&text);
            Node::Reference(updated)
        }
        other => other.clone(),
    }
}

fn with_raw_content(node: &Node, content: String) -> Node {
    match node {
        Node::Raw(lang, _) => Node::Raw(lang.clone(), content),
        Node::Html(_) => Node::Html(content),
        other => other.clone(),
    }
}
