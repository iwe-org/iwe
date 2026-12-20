use std::collections::HashSet;

use super::*;
use crate::graph::arena::NodeStore;
use crate::model::NodesMap;
use crate::model::ids::alloc_node_id;
use crate::model::inline::Inline;
use crate::model::node::{ColumnAlignment, Node, Reference, ReferenceType};

#[derive(Default)]
struct ImportIds {
    map: NodesMap,
    seen: HashSet<NodeId>,
}

impl ImportIds {
    fn resolve(&mut self, id: NodeId) -> NodeId {
        if self.seen.insert(id) {
            id
        } else {
            alloc_node_id()
        }
    }
}

pub struct GraphBuilder<'a> {
    id: NodeId,
    store: &'a mut dyn NodeStore,
    insert: bool,
}

impl<'a> GraphBuilder<'a> {
    pub fn node(&self) -> &GraphNode {
        self.store.graph_node(self.id)
    }

    pub fn insert(&self) -> bool {
        self.insert
    }

    pub fn new(store: &'a mut dyn NodeStore, id: NodeId) -> GraphBuilder<'a> {
        GraphBuilder {
            id,
            store,
            insert: true,
        }
    }

    pub fn to_parent(&mut self) -> &mut Self {
        loop {
            let id = self.id;
            self.id = self.node().prev_id().unwrap();

            if self.node().is_parent_of(id) {
                return self;
            }
        }
    }

    pub fn prev_is_root(&self) -> bool {
        self.node()
            .prev_id()
            .is_some_and(|id| self.store.graph_node(id).is_root())
    }

    pub fn set_insert(&mut self, insert: bool) -> &mut Self {
        self.insert = insert;
        self
    }

    pub fn add_line(&mut self, inlines: Inlines) -> LineId {
        self.store.add_line(inlines)
    }

    pub fn child_builder(&mut self, id: NodeId) -> GraphBuilder<'_> {
        GraphBuilder::new(&mut *self.store, id)
    }

    pub fn quote(&mut self) {
        self.quote_and(|_| {})
    }

    pub fn footnote(&mut self, label: &str) {
        self.footnote_and(label, |_| {})
    }

    pub fn footnote_and<F>(&mut self, label: &str, f: F)
    where
        F: FnOnce(&mut GraphBuilder),
    {
        let new_id = self.store.new_node_id();
        self.add_node_and(
            GraphNode::new_footnote(self.id, new_id, label.to_string()),
            f,
        );
    }

    pub fn table(
        &mut self,
        header: Vec<LineId>,
        alignment: Vec<ColumnAlignment>,
        rows: Vec<Vec<LineId>>,
    ) {
        self.table_and(header, alignment, rows, |_| {});
    }

    pub fn quote_and<F>(&mut self, f: F)
    where
        F: FnOnce(&mut GraphBuilder),
    {
        let new_id = self.store.new_node_id();
        self.add_node_and(GraphNode::new_quote(self.id, new_id), f);
    }

    pub fn table_and<F>(
        &mut self,
        header: Vec<LineId>,
        alignment: Vec<ColumnAlignment>,
        rows: Vec<Vec<LineId>>,
        f: F,
    ) where
        F: FnOnce(&mut GraphBuilder),
    {
        let new_id = self.store.new_node_id();
        self.add_node_and(
            GraphNode::new_table(self.id, new_id, header, alignment, rows),
            f,
        );
    }

    pub fn horizontal_rule(&mut self) {
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_rule(self.id, new_id));
    }

    pub fn comment(&mut self, text: &str) {
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_comment(self.id, new_id, text.to_string()));
    }

    pub fn html(&mut self, text: &str) {
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_html(self.id, new_id, text.to_string()));
    }

    pub fn bullet_list(&mut self) {
        self.bullet_list_and(|_| {});
    }

    pub fn ordered_list(&mut self, start: u64) {
        self.ordered_list_and(start, |_| {});
    }

    pub fn bullet_list_and<F>(&mut self, f: F)
    where
        F: FnOnce(&mut GraphBuilder),
    {
        let new_id = self.store.new_node_id();
        self.add_node_and(GraphNode::new_bullet_list(self.id, new_id), f);
    }

    pub fn ordered_list_and<F>(&mut self, start: u64, f: F)
    where
        F: FnOnce(&mut GraphBuilder),
    {
        let new_id = self.store.new_node_id();
        self.add_node_and(GraphNode::new_ordered_list(self.id, new_id, start), f);
    }

    pub fn section_text(&mut self, text: &str) -> &mut Self {
        self.section_with_step(1, Inline::from_string(text))
    }

    pub fn section_text_and<F>(&mut self, text: &str, f: F) -> &mut Self
    where
        F: FnOnce(&mut GraphBuilder),
    {
        self.section_with_step_and(1, Inline::from_string(text), f)
    }

    pub fn section(&mut self, inlines: Inlines) {
        self.section_with_step(1, inlines);
    }

    pub fn section_and<F>(&mut self, inlines: Inlines, f: F)
    where
        F: FnOnce(&mut GraphBuilder),
    {
        self.section_with_step_and(1, inlines, f);
    }

    pub fn section_with_step(&mut self, step: u8, inlines: Inlines) -> &mut Self {
        self.section_with_step_and(step, inlines, |_| {})
    }

    pub fn section_with_step_and<F>(&mut self, step: u8, inlines: Inlines, f: F) -> &mut Self
    where
        F: FnOnce(&mut GraphBuilder),
    {
        let line_id = self.store.add_line(inlines);
        let new_id = self.store.new_node_id();
        self.add_node_and(GraphNode::new_section(self.id, new_id, line_id, step), f);
        self
    }

    pub fn leaf_text(&mut self, text: &str) -> &mut Self {
        let line_id = self.store.add_line(Inline::from_string(text));
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_leaf(self.id, new_id, line_id));
        self
    }

    pub fn leaf(&mut self, block: Inlines) {
        let line_id = self.store.add_line(block);
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_leaf(self.id, new_id, line_id));
    }

    pub fn raw(&mut self, block: &str, lang: Option<String>) {
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_raw_leaf(
            self.id,
            new_id,
            block.to_string(),
            lang,
        ));
    }

    pub fn reference(&mut self, key: &Key) {
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_ref(
            self.id,
            new_id,
            Target::path(key.clone()),
            Vec::new(),
            ReferenceType::Regular,
            Vec::new(),
        ));
    }

    pub fn reference_with_inlines(
        &mut self,
        target: Target,
        inlines: Inlines,
        reference_type: ReferenceType,
        comments: Vec<String>,
    ) {
        let new_id = self.store.new_node_id();
        self.add_node(GraphNode::new_ref(
            self.id,
            new_id,
            target,
            inlines,
            reference_type,
            comments,
        ));
    }

    fn add_node(&mut self, node: GraphNode) {
        self.add_node_and(node, |_| {});
    }

    fn add_node_and<F>(&mut self, node: GraphNode, f: F)
    where
        F: FnOnce(&mut GraphBuilder<'_>),
    {
        let child_id = node.id();
        if self.insert {
            self.store
                .update_node(self.id, &mut |n| n.set_child_id(child_id));
            self.insert = false;
        } else {
            self.store
                .update_node(self.id, &mut |n| n.set_next_id(child_id));
        }

        let insertable = node.insertable();
        self.id = child_id;
        self.store.add_graph_node(node);

        f(&mut GraphBuilder {
            id: child_id,
            store: &mut *self.store,
            insert: insertable,
        });
    }

    fn attach_node(&mut self, node: GraphNode) -> GraphBuilder<'_> {
        let child_id = node.id();
        if self.insert {
            self.store
                .update_node(self.id, &mut |n| n.set_child_id(child_id));
            self.insert = false;
        } else {
            self.store
                .update_node(self.id, &mut |n| n.set_next_id(child_id));
        }

        let insertable = node.insertable();
        self.store.add_graph_node(node);

        GraphBuilder {
            id: child_id,
            store: &mut *self.store,
            insert: insertable,
        }
    }

    #[cfg(test)]
    fn add_new_node_and<F>(&mut self, node: Node, f: F)
    where
        F: FnOnce(&mut GraphBuilder),
    {
        let id = self.store.new_node_id();
        f(&mut self.add_new_node_with_id(node, id));
    }

    fn add_new_node_with_id(&mut self, node: Node, id: NodeId) -> GraphBuilder<'_> {
        match node {
            Node::Document(_, _) => panic!("Document node is not allowed"),
            Node::Section(step, inlines) => {
                let line_id = self.store.add_line(inlines);
                self.attach_node(GraphNode::new_section(self.id, id, line_id, step))
            }
            Node::Quote() => self.attach_node(GraphNode::new_quote(self.id, id)),
            Node::Footnote(label) => self.attach_node(GraphNode::new_footnote(self.id, id, label)),
            Node::BulletList() => self.attach_node(GraphNode::new_bullet_list(self.id, id)),
            Node::OrderedList(start) => {
                self.attach_node(GraphNode::new_ordered_list(self.id, id, start))
            }
            Node::Leaf(inlines) => {
                let line_id = self.store.add_line(inlines);
                self.attach_node(GraphNode::new_leaf(self.id, id, line_id))
            }
            Node::Item(checked, inlines) => {
                let line_id = self
                    .store
                    .add_line(crate::model::inline::prepend_checkbox(checked, inlines));
                self.attach_node(GraphNode::new_section(self.id, id, line_id, 1))
            }
            Node::Raw(lang, content) => self.attach_node(GraphNode::new_raw_leaf(
                self.id,
                id,
                content.to_string(),
                lang,
            )),
            Node::HorizontalRule() => self.attach_node(GraphNode::new_rule(self.id, id)),
            Node::Comment(text) => self.attach_node(GraphNode::new_comment(self.id, id, text)),
            Node::Html(text) => self.attach_node(GraphNode::new_html(self.id, id, text)),
            Node::Reference(Reference {
                target,
                inlines,
                reference_type,
                display_url: _,
                comments,
            }) => self.attach_node(GraphNode::new_ref(
                self.id,
                id,
                target.clone(),
                inlines.clone(),
                reference_type,
                comments,
            )),
            Node::Table(table) => {
                let header_line_ids = table
                    .header
                    .iter()
                    .map(|inlines| self.store.add_line(inlines.clone()))
                    .collect();

                let rows = table
                    .rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|inlines| self.store.add_line(inlines.clone()))
                            .collect()
                    })
                    .collect();

                self.attach_node(GraphNode::new_table(
                    self.id,
                    id,
                    header_line_ids,
                    table.alignment.clone(),
                    rows,
                ))
            }
        }
    }

    pub fn insert_from_iter<'b>(&mut self, iter: impl NodeIter<'b>) -> NodesMap {
        let mut ids = ImportIds::default();
        self.insert_nodes(iter, &mut ids);
        ids.map
    }

    fn insert_nodes<'b>(&mut self, iter: impl NodeIter<'b>, ids: &mut ImportIds) {
        self.walk_nodes(iter, ids, true);
    }

    fn walk_nodes<'b>(&mut self, iter: impl NodeIter<'b>, ids: &mut ImportIds, insert: bool) {
        self.insert = insert;

        if iter.is_document() {
            self.walk_nodes(iter.child().unwrap(), ids, insert);
            return;
        }

        let mut cursor = Some(iter);

        while let Some(current) = cursor {
            let Some(node) = current.node() else { return };

            let id = ids.resolve(current.iter_id());
            if let Some(range) = current.line_range() {
                ids.map.push((id, range));
            }

            let mut anchor = self.add_new_node_with_id(node, id);

            if let Some(child) = current.child() {
                anchor.walk_nodes(child, ids, true);
            }

            self.id = id;
            self.insert = false;

            cursor = current.next();
        }
    }

    pub fn link_node_id(&mut self, node_id: NodeId) {
        if self.insert {
            self.store
                .update_node(self.id, &mut |n| n.set_child_id(node_id));
            self.insert = false;
        } else {
            self.store
                .update_node(self.id, &mut |n| n.set_next_id(node_id));
        }

        self.id = node_id;
    }

    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn set_id(&mut self, id: NodeId) {
        self.id = id;
    }
}

#[cfg(test)]
mod test {
    use super::{Graph, GraphContext, GraphNodePointer, Tree};
    use crate::markdown::MarkdownReader;
    use crate::model::inline::Inline;
    use crate::model::node::{Node, NodePointer};
    use indoc::indoc;

    #[test]
    pub fn simple_tree() {
        let graph = Graph::with(|graph| {
            graph
                .build_key(&"key".into())
                .add_new_node_and(Node::Leaf(vec![Inline::Str("item".to_string())]), |_| {})
        });

        let visitor = GraphNodePointer::new(&graph, graph.get_document_id(&"key".into()));

        assert_eq!(
            Tree {
                id: 0,
                line_range: None,
                node: Node::Document("key".into(), None),
                children: vec![Tree {
                    id: 1,
                    line_range: None,
                    node: Node::Leaf(vec![Inline::Str("item".to_string())]),
                    children: vec![]
                }]
            },
            visitor.collect_tree()
        )
    }

    #[test]
    pub fn nested_tree() {
        let graph = Graph::with(|graph| {
            graph.build_key(&"key".into()).add_new_node_and(
                Node::Section(1, vec![Inline::Str("item".to_string())]),
                |f| {
                    f.add_new_node_and(Node::Leaf(vec![Inline::Str("item".to_string())]), |_| {});
                },
            )
        });

        let visitor = GraphNodePointer::new(&graph, graph.get_document_id(&"key".into()));

        assert_eq!(
            Tree {
                id: 0,
                line_range: None,
                node: Node::Document("key".into(), None),
                children: vec![Tree {
                    id: 1,
                    line_range: None,
                    node: Node::Section(1, vec![Inline::Str("item".to_string())]),
                    children: vec![Tree {
                        id: 2,
                        line_range: None,
                        node: Node::Leaf(vec![Inline::Str("item".to_string())]),
                        children: vec![]
                    }]
                }]
            },
            visitor.collect_tree()
        )
    }

    #[test]
    pub fn graph_form_tree() {
        let mut source = Graph::new();
        source.from_markdown(
            "key".into(),
            indoc! { "
                # section

                item
                "},
            MarkdownReader::new(),
        );
        let tree = (&source).collect(&"key".into());

        let mut graph = Graph::new();

        graph.build_key_from_iter(&"key".into(), tree.iter());

        assert_eq(
            graph,
            indoc! { "
                # section

                item
                "},
        );
    }

    #[test]
    pub fn add_new_node_leaf() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .add_new_node_and(Node::Leaf(vec![Inline::Str("item".to_string())]), |_| {})
            }),
            indoc! {"
            item
            "},
        )
    }

    #[test]
    pub fn add_new_node_one_list() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .add_new_node_and(Node::BulletList(), |f| {
                        f.add_new_node_and(
                            Node::Section(1, vec![Inline::Str("item".to_string())]),
                            |_| {},
                        )
                    })
            }),
            indoc! {"
            - item
            "},
        )
    }

    #[test]
    pub fn add_new_node_list_list() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .add_new_node_and(Node::BulletList(), |list| {
                        list.add_new_node_and(
                            Node::Section(1, vec![Inline::Str("item".to_string())]),
                            |section| {
                                section.add_new_node_and(Node::BulletList(), |list| {
                                    list.add_new_node_and(
                                        Node::Section(1, vec![Inline::Str("item2".to_string())]),
                                        |_| {},
                                    );
                                });
                            },
                        )
                    })
            }),
            indoc! {"
            - item
              - item2
            "},
        )
    }

    fn assert_eq(expected: Graph, actual: &str) {
        let mut actual_graph = Graph::new();
        actual_graph.from_markdown("key".into(), actual, MarkdownReader::new());

        assert_eq!(expected, actual_graph);
    }
}
