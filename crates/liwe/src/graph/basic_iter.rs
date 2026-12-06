use super::graph_node::GraphNode;
use super::Graph;
use super::GraphContext;
use crate::model::inline::text_to_inlines;
use crate::model::node::Node;
use crate::model::node::NodeIter;
use crate::model::node::NodePointer;
use crate::model::node::Reference;
use crate::model::node::ReferenceType;
use crate::model::node::Table;
use crate::model::node::Target;
use crate::model::LineRange;
use crate::model::NodeId;

pub struct GraphNodePointer<'a> {
    id: NodeId,
    graph: &'a Graph,
}

impl<'a> GraphNodePointer<'a> {
    pub fn new(graph: &'a Graph, id: NodeId) -> Self {
        GraphNodePointer { id, graph }
    }
}

impl<'a> NodePointer<'a> for GraphNodePointer<'a> {
    fn id(&self) -> Option<NodeId> {
        Some(self.id)
    }

    fn next_id(&self) -> Option<NodeId> {
        self.graph.graph_node(self.id).next_id()
    }

    fn child_id(&self) -> Option<NodeId> {
        self.graph.graph_node(self.id).child_id()
    }

    fn prev_id(&self) -> Option<NodeId> {
        self.graph.graph_node(self.id).prev_id()
    }

    fn to_node(&self, id: NodeId) -> Self {
        GraphNodePointer {
            id,
            graph: self.graph,
        }
    }

    fn to_key(&self, key: crate::model::Key) -> Option<Self> {
        self.graph.get_node_id(&key).map(|id| GraphNodePointer {
            id,
            graph: self.graph,
        })
    }

    fn to_target(&self, target: &Target) -> Option<Self> {
        self.graph.resolve(target).and_then(|key| self.to_key(key))
    }
}

impl<'a> NodeIter<'a> for GraphNodePointer<'a> {
    fn iter_id(&self) -> NodeId {
        self.id
    }

    fn line_range(&self) -> Option<LineRange> {
        self.graph.node_line_range(self.id)
    }

    fn next(&self) -> Option<Self> {
        self.graph
            .graph_node(self.id)
            .next_id()
            .map(|id| GraphNodePointer {
                graph: self.graph,
                id,
            })
    }

    fn child(&self) -> Option<Self> {
        self.graph
            .graph_node(self.id)
            .child_id()
            .map(|id| GraphNodePointer {
                graph: self.graph,
                id,
            })
    }

    fn node(&self) -> Option<Node> {
        match self.graph.graph_node(self.id) {
            GraphNode::Empty => None,
            GraphNode::Document(document) => Some(Node::Document(
                document.key().clone(),
                self.graph.frontmatter.get(document.key()).cloned(),
            )),
            GraphNode::Section(section) => {
                let inlines = self.graph.get_line(section.line_id()).normalize(self.graph);
                let parent_is_list = self
                    .to_parent()
                    .map(|p| p.is_bullet_list() || p.is_ordered_list())
                    .unwrap_or(false);
                if parent_is_list {
                    let (checked, stripped) =
                        crate::model::inline::detect_and_strip_checkbox(&inlines);
                    Some(Node::Item(checked, stripped))
                } else {
                    Some(Node::Section(section.step(), inlines))
                }
            }
            GraphNode::Quote(_) => Some(Node::Quote()),
            GraphNode::Footnote(footnote) => Some(Node::Footnote(footnote.label().to_string())),
            GraphNode::BulletList(_) => Some(Node::BulletList()),
            GraphNode::OrderedList(list) => Some(Node::OrderedList(list.start())),
            GraphNode::Leaf(leaf) => Some(Node::Leaf(
                self.graph.get_line(leaf.line_id()).normalize(self.graph),
            )),
            GraphNode::Raw(raw) => Some(Node::Raw(raw.lang(), raw.content().to_string())),
            GraphNode::HorizontalRule(_) => Some(Node::HorizontalRule()),
            GraphNode::Comment(comment) => Some(Node::Comment(comment.text().to_string())),
            GraphNode::Html(html) => Some(Node::Html(html.text().to_string())),
            GraphNode::Reference(reference) => {
                let inlines = match reference.reference_type() {
                    ReferenceType::Regular if self.graph.normalize_ref_text() => reference
                        .target()
                        .path_key()
                        .and_then(|key| self.graph.get_ref_text(key))
                        .map(|title| text_to_inlines(&title))
                        .unwrap_or_else(|| reference.inlines().clone()),
                    ReferenceType::Regular | ReferenceType::WikiLinkPiped => {
                        reference.inlines().clone()
                    }
                    ReferenceType::WikiLink => Vec::new(),
                };

                let display_url = match reference.reference_type() {
                    ReferenceType::WikiLink | ReferenceType::WikiLinkPiped => {
                        Some(self.graph.wiki_display(reference.target()))
                    }
                    ReferenceType::Regular => None,
                };

                Some(Node::Reference(Reference {
                    target: reference.target().clone(),
                    inlines,
                    reference_type: reference.reference_type(),
                    display_url,
                    comments: reference.comments().clone(),
                }))
            }
            GraphNode::Table(table) => Some(Node::Table(Table {
                header: table
                    .header()
                    .iter()
                    .map(|id| self.graph.get_line(*id).normalize(self.graph))
                    .collect(),
                rows: table
                    .rows()
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|id| self.graph.get_line(*id).normalize(self.graph))
                            .collect()
                    })
                    .collect(),
                alignment: table.alignment().clone(),
            })),
        }
    }
}
