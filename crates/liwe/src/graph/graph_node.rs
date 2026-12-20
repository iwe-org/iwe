use crate::graph::Graph;
use crate::model::node::{ColumnAlignment, ReferenceType};
use crate::model::reference::Target;
use crate::model::{Inlines, Key, LineId, MaybeLineId, MaybeNodeId, NodeId, to_plain_text};

#[derive(Clone, Debug, PartialEq)]
pub enum GraphNode {
    Empty,
    Document(Document),
    Section(Section),
    Quote(Quote),
    Footnote(Footnote),
    BulletList(BulletList),
    OrderedList(OrderedList),
    Leaf(Leaf),
    Raw(RawLeaf),
    HorizontalRule(HorizontalRule),
    Reference(Reference),
    Table(Table),
    Comment(TextLeaf),
    Html(TextLeaf),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    id: NodeId,

    child: MaybeNodeId,

    key: Key,
}

impl Document {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn key(&self) -> &Key {
        &self.key
    }

    pub fn child_id(&self) -> MaybeNodeId {
        self.child
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,
    child: MaybeNodeId,

    line: LineId,
    step: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,
    child: MaybeNodeId,
}

impl Quote {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn child_id(&self) -> MaybeNodeId {
        self.child
    }

    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Footnote {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,
    child: MaybeNodeId,

    label: Box<str>,
}

impl Footnote {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn child_id(&self) -> MaybeNodeId {
        self.child
    }

    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

impl Section {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn line_id(&self) -> LineId {
        self.line
    }

    pub fn step(&self) -> u8 {
        self.step
    }

    pub fn child_id(&self) -> MaybeNodeId {
        self.child
    }
    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BulletList {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,
    child: MaybeNodeId,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OrderedList {
    id: NodeId,
    start: u64,

    prev: NodeId,
    next: MaybeNodeId,
    child: MaybeNodeId,
}

impl BulletList {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn child_id(&self) -> MaybeNodeId {
        self.child
    }
    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

impl OrderedList {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn start(&self) -> u64 {
        self.start
    }

    pub fn child_id(&self) -> MaybeNodeId {
        self.child
    }
    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leaf {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,

    line: LineId,
}

impl Leaf {
    pub fn line_id(&self) -> LineId {
        self.line
    }

    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RawLeaf {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,

    data: Box<RawData>,
}

#[derive(Clone, Debug, PartialEq)]
struct RawData {
    lang: Option<String>,
    content: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,

    data: Box<TableData>,
}

#[derive(Clone, Debug, PartialEq)]
struct TableData {
    header: Vec<LineId>,
    alignment: Vec<ColumnAlignment>,
    rows: Vec<Vec<LineId>>,
}

impl Table {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn header(&self) -> &Vec<LineId> {
        &self.data.header
    }

    pub fn alignment(&self) -> &Vec<ColumnAlignment> {
        &self.data.alignment
    }

    pub fn rows(&self) -> &Vec<Vec<LineId>> {
        &self.data.rows
    }

    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

impl RawLeaf {
    pub fn lang(&self) -> Option<String> {
        self.data.lang.clone()
    }

    pub fn content(&self) -> &str {
        &self.data.content
    }

    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HorizontalRule {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,
}
impl HorizontalRule {
    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextLeaf {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,

    text: Box<str>,
}

impl TextLeaf {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    id: NodeId,

    prev: NodeId,
    next: MaybeNodeId,

    data: Box<ReferenceData>,
}

#[derive(Clone, Debug, PartialEq)]
struct ReferenceData {
    target: Target,
    inlines: Inlines,
    reference_type: ReferenceType,
    comments: Vec<String>,
}

impl Reference {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn target(&self) -> &Target {
        &self.data.target
    }

    pub fn text(&self) -> String {
        to_plain_text(&self.data.inlines)
    }

    pub fn inlines(&self) -> &Inlines {
        &self.data.inlines
    }

    pub fn next_id(&self) -> MaybeNodeId {
        self.next
    }

    pub fn reference_type(&self) -> ReferenceType {
        self.data.reference_type
    }

    pub fn comments(&self) -> &Vec<String> {
        &self.data.comments
    }
}

impl GraphNode {
    pub fn prev_id(&self) -> MaybeNodeId {
        match self {
            GraphNode::Section(section) => Some(section.prev),
            GraphNode::Quote(quote) => Some(quote.prev),
            GraphNode::Footnote(footnote) => Some(footnote.prev),
            GraphNode::BulletList(list) => Some(list.prev),
            GraphNode::OrderedList(list) => Some(list.prev),
            GraphNode::Leaf(leaf) => Some(leaf.prev),
            GraphNode::Reference(reference) => Some(reference.prev),
            GraphNode::HorizontalRule(rule) => Some(rule.prev),
            GraphNode::Raw(raw) => Some(raw.prev),
            GraphNode::Comment(comment) | GraphNode::Html(comment) => Some(comment.prev),
            GraphNode::Table(table) => Some(table.prev),
            GraphNode::Document(_) => None,
            GraphNode::Empty => None,
        }
    }

    pub fn id(&self) -> NodeId {
        match self {
            GraphNode::Document(document) => document.id,
            GraphNode::Section(section) => section.id,
            GraphNode::Quote(quote) => quote.id,
            GraphNode::Footnote(footnote) => footnote.id,
            GraphNode::HorizontalRule(rule) => rule.id,
            GraphNode::BulletList(list) => list.id,
            GraphNode::OrderedList(list) => list.id,
            GraphNode::Leaf(leaf) => leaf.id,
            GraphNode::Raw(leaf) => leaf.id,
            GraphNode::Comment(comment) | GraphNode::Html(comment) => comment.id,
            GraphNode::Table(table) => table.id,
            GraphNode::Reference(reference) => reference.id,
            GraphNode::Empty => panic!(),
        }
    }

    pub fn is_ref(&self) -> bool {
        matches!(self, GraphNode::Reference(_))
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, GraphNode::Empty)
    }

    pub fn is_leaf(&self) -> bool {
        matches!(
            self,
            GraphNode::Leaf(_)
                | GraphNode::Raw(_)
                | GraphNode::Reference(_)
                | GraphNode::HorizontalRule(_)
                | GraphNode::Comment(_)
                | GraphNode::Html(_)
        )
    }

    pub fn is_table(&self) -> bool {
        matches!(self, GraphNode::Table(_))
    }

    pub fn is_ordered_list(&self) -> bool {
        matches!(self, GraphNode::OrderedList(_))
    }

    pub fn is_bullet_list(&self) -> bool {
        matches!(self, GraphNode::BulletList(_))
    }

    pub fn is_document(&self) -> bool {
        matches!(self, GraphNode::Document(_))
    }

    pub fn is_raw_leaf(&self) -> bool {
        matches!(self, GraphNode::Raw(_))
    }

    pub fn is_list(&self) -> bool {
        matches!(self, GraphNode::BulletList(_) | GraphNode::OrderedList(_))
    }

    pub fn is_quote(&self) -> bool {
        matches!(self, GraphNode::Quote(_))
    }

    pub fn is_footnote(&self) -> bool {
        matches!(self, GraphNode::Footnote(_))
    }

    pub fn footnote_label(&self) -> Option<&str> {
        match self {
            GraphNode::Footnote(footnote) => Some(&footnote.label),
            _ => None,
        }
    }

    pub fn is_rule(&self) -> bool {
        matches!(self, GraphNode::HorizontalRule(_))
    }

    pub fn is_section(&self) -> bool {
        matches!(self, GraphNode::Section(_))
    }

    pub fn is_reference(&self) -> bool {
        matches!(self, GraphNode::Reference(_))
    }

    pub fn is_horizontal_rule(&self) -> bool {
        matches!(self, GraphNode::HorizontalRule(_))
    }

    pub fn is_raw(&self) -> bool {
        matches!(self, GraphNode::Raw(_))
    }

    pub fn is_root(&self) -> bool {
        matches!(self, GraphNode::Document(_))
    }

    pub fn line_id(&self) -> MaybeLineId {
        match self {
            GraphNode::Section(section) => Some(section.line),
            GraphNode::Leaf(leaf) => Some(leaf.line),
            _ => None,
        }
    }

    pub fn line_ids(&self) -> Vec<LineId> {
        match self {
            GraphNode::Section(section) => vec![section.line],
            GraphNode::Leaf(leaf) => vec![leaf.line],
            GraphNode::Table(table) => {
                let mut ids = table.data.header.clone();
                ids.extend(table.data.rows.iter().flatten().copied());
                ids
            }
            _ => Vec::new(),
        }
    }

    pub fn next_id(&self) -> MaybeNodeId {
        match self {
            GraphNode::Section(section) => section.next,
            GraphNode::Quote(quote) => quote.next,
            GraphNode::Footnote(footnote) => footnote.next,
            GraphNode::HorizontalRule(quote) => quote.next,
            GraphNode::BulletList(list) => list.next,
            GraphNode::OrderedList(list) => list.next,
            GraphNode::Leaf(leaf) => leaf.next,
            GraphNode::Raw(leaf) => leaf.next,
            GraphNode::Comment(comment) | GraphNode::Html(comment) => comment.next,
            GraphNode::Table(table) => table.next,
            GraphNode::Reference(reference) => reference.next,
            GraphNode::Document(_) => None,
            GraphNode::Empty => panic!(),
        }
    }

    pub fn to_symbol(&self) -> String {
        match self {
            GraphNode::Section(_) => "S",
            GraphNode::Quote(_) => "Q",
            GraphNode::Footnote(_) => "N",
            GraphNode::HorizontalRule(_) => "R",
            GraphNode::BulletList(_) => "L",
            GraphNode::OrderedList(_) => "L",
            GraphNode::Leaf(_) => "F",
            GraphNode::Raw(_) => "C",
            GraphNode::Comment(_) => "M",
            GraphNode::Html(_) => "H",
            GraphNode::Reference(_) => "R",
            GraphNode::Document(_) => "D",
            GraphNode::Table(_) => "T",
            GraphNode::Empty => "-",
        }
        .to_string()
    }

    pub fn child_id(&self) -> MaybeNodeId {
        match self {
            GraphNode::Document(document) => document.child,
            GraphNode::Section(section) => section.child,
            GraphNode::Quote(quote) => quote.child,
            GraphNode::Footnote(footnote) => footnote.child,
            GraphNode::BulletList(list) => list.child,
            GraphNode::OrderedList(list) => list.child,
            _ => None,
        }
    }

    pub fn is_parent_of(&self, other: NodeId) -> bool {
        self.child_id().is_some() && self.child_id().unwrap() == other
    }

    pub fn is_prev_of(&self, other: NodeId) -> bool {
        self.next_id().is_some() && self.next_id().unwrap() == other
    }

    pub fn set_next_id(&mut self, next: NodeId) {
        match self {
            GraphNode::Section(section) => section.next = Some(next),
            GraphNode::Quote(quote) => quote.next = Some(next),
            GraphNode::Footnote(footnote) => footnote.next = Some(next),
            GraphNode::BulletList(list) => list.next = Some(next),
            GraphNode::OrderedList(list) => list.next = Some(next),
            GraphNode::Leaf(leaf) => leaf.next = Some(next),
            GraphNode::HorizontalRule(rule) => rule.next = Some(next),
            GraphNode::Raw(leaf) => leaf.next = Some(next),
            GraphNode::Comment(comment) | GraphNode::Html(comment) => comment.next = Some(next),
            GraphNode::Table(table) => table.next = Some(next),
            GraphNode::Reference(reference) => reference.next = Some(next),
            GraphNode::Document(_) => panic!("cant set next for document"),
            GraphNode::Empty => panic!(),
        }
    }

    pub fn set_child_id(&mut self, child: NodeId) {
        match self {
            GraphNode::Document(document) => document.child = Some(child),
            GraphNode::Section(section) => section.child = Some(child),
            GraphNode::Quote(quote) => quote.child = Some(child),
            GraphNode::Footnote(footnote) => footnote.child = Some(child),
            GraphNode::BulletList(list) => list.child = Some(child),
            GraphNode::OrderedList(list) => list.child = Some(child),
            GraphNode::Leaf(_) => panic!("cant set child for leaf"),
            GraphNode::Raw(_) => panic!("cant set child for raw"),
            GraphNode::Comment(_) => panic!("cant set child for comment"),
            GraphNode::Html(_) => panic!("cant set child for html"),
            GraphNode::Table(_) => panic!("cant set child for table"),
            GraphNode::HorizontalRule(_) => panic!("cant set child for rule"),
            GraphNode::Reference(_) => panic!("cant set child for reference"),
            GraphNode::Empty => panic!(),
        }
    }

    pub fn insertable(&self) -> bool {
        match self {
            GraphNode::Document(_) => true,
            GraphNode::Section(_) => true,
            GraphNode::Quote(_) => true,
            GraphNode::Footnote(_) => true,
            GraphNode::BulletList(_) => true,
            GraphNode::OrderedList(_) => true,
            GraphNode::Leaf(_) => false,
            GraphNode::Raw(_) => false,
            GraphNode::Comment(_) => false,
            GraphNode::Html(_) => false,
            GraphNode::HorizontalRule(_) => false,
            GraphNode::Reference(_) => false,
            GraphNode::Table(_) => false,
            GraphNode::Empty => false,
        }
    }

    pub fn new_leaf(prev: NodeId, id: NodeId, line: LineId) -> GraphNode {
        GraphNode::Leaf(Leaf {
            id,
            prev,
            next: None,
            line,
        })
    }

    pub fn new_raw_leaf(
        prev: NodeId,
        id: NodeId,
        content: String,
        lang: Option<String>,
    ) -> GraphNode {
        GraphNode::Raw(RawLeaf {
            id,
            prev,
            next: None,
            data: Box::new(RawData { lang, content }),
        })
    }

    pub fn new_table(
        prev: NodeId,
        id: NodeId,
        header: Vec<LineId>,
        alignment: Vec<ColumnAlignment>,
        rows: Vec<Vec<LineId>>,
    ) -> GraphNode {
        GraphNode::Table(Table {
            id,
            prev,
            next: None,
            data: Box::new(TableData {
                header,
                alignment,
                rows,
            }),
        })
    }

    pub fn new_ref(
        prev: NodeId,
        id: NodeId,
        target: Target,
        inlines: Inlines,
        reference_type: ReferenceType,
        comments: Vec<String>,
    ) -> GraphNode {
        GraphNode::Reference(Reference {
            id,
            prev,
            next: None,
            data: Box::new(ReferenceData {
                target,
                inlines,
                reference_type,
                comments,
            }),
        })
    }

    pub fn new_comment(prev: NodeId, id: NodeId, text: String) -> GraphNode {
        GraphNode::Comment(TextLeaf {
            id,
            prev,
            next: None,
            text: text.into_boxed_str(),
        })
    }

    pub fn new_html(prev: NodeId, id: NodeId, text: String) -> GraphNode {
        GraphNode::Html(TextLeaf {
            id,
            prev,
            next: None,
            text: text.into_boxed_str(),
        })
    }

    pub fn new_bullet_list(prev: NodeId, id: NodeId) -> GraphNode {
        GraphNode::BulletList(BulletList {
            id,
            prev,
            next: None,
            child: None,
        })
    }

    pub fn new_ordered_list(prev: NodeId, id: NodeId, start: u64) -> GraphNode {
        GraphNode::OrderedList(OrderedList {
            id,
            start,
            prev,
            next: None,
            child: None,
        })
    }

    pub fn new_quote(prev: NodeId, id: NodeId) -> GraphNode {
        GraphNode::Quote(Quote {
            id,
            prev,
            next: None,
            child: None,
        })
    }

    pub fn new_footnote(prev: NodeId, id: NodeId, label: String) -> GraphNode {
        GraphNode::Footnote(Footnote {
            id,
            prev,
            next: None,
            child: None,
            label: label.into_boxed_str(),
        })
    }

    pub fn new_rule(prev: NodeId, id: NodeId) -> GraphNode {
        GraphNode::HorizontalRule(HorizontalRule {
            id,
            prev,
            next: None,
        })
    }

    pub fn new_section(prev: NodeId, id: NodeId, line: LineId, step: u8) -> GraphNode {
        GraphNode::Section(Section {
            id,
            prev,
            next: None,
            child: None,
            line,
            step,
        })
    }
    pub fn new_root(key: Key, id: NodeId) -> GraphNode {
        GraphNode::Document(Document {
            id,
            child: None,
            key,
        })
    }

    pub fn is_ordered(&self) -> bool {
        match self {
            GraphNode::BulletList(_) => false,
            GraphNode::OrderedList(_) => true,
            _ => false,
        }
    }

    pub fn key(&self) -> Option<Key> {
        match self {
            GraphNode::Document(document) => Some(document.key.clone()),
            _ => None,
        }
    }

    pub fn content(&self) -> Option<String> {
        match self {
            GraphNode::Raw(document) => Some(document.data.content.clone()),
            _ => None,
        }
    }

    pub fn lang(&self) -> Option<String> {
        match self {
            GraphNode::Raw(document) => document.data.lang.clone(),
            _ => None,
        }
    }

    pub fn table_header(&self) -> Option<Vec<LineId>> {
        match self {
            GraphNode::Table(table) => Some(table.data.header.clone()),
            _ => None,
        }
    }

    pub fn table_rows(&self) -> Option<Vec<Vec<LineId>>> {
        match self {
            GraphNode::Table(table) => Some(table.data.rows.clone()),
            _ => None,
        }
    }

    pub fn table_alignment(&self) -> Option<Vec<ColumnAlignment>> {
        match self {
            GraphNode::Table(table) => Some(table.data.alignment.clone()),
            _ => None,
        }
    }

    pub fn ref_target(&self) -> Option<Target> {
        match self {
            GraphNode::Reference(reference) => Some(reference.data.target.clone()),
            _ => None,
        }
    }

    pub fn targets(&self, graph: &Graph) -> Vec<Target> {
        match self {
            GraphNode::Reference(reference) => vec![reference.data.target.clone()],
            GraphNode::Section(section) => graph.get_line(section.line).targets(),
            GraphNode::Leaf(leaf) => graph.get_line(leaf.line).targets(),
            GraphNode::Table(table) => table
                .data
                .header
                .iter()
                .chain(table.data.rows.iter().flatten())
                .flat_map(|line_id| graph.get_line(*line_id).targets())
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn ref_type(&self) -> Option<ReferenceType> {
        match self {
            GraphNode::Reference(reference) => Some(reference.data.reference_type),
            _ => None,
        }
    }

    pub fn ref_text(&self) -> String {
        match self {
            GraphNode::Reference(reference) => reference.text(),
            _ => panic!(),
        }
    }
}
