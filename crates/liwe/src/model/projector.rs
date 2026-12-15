use crate::model::config::{Format, RefsPath};
use crate::model::frontmatter::UNPARSED_FRONTMATTER;
use crate::model::inline::{Inline, Inlines, prepend_checkbox};
use crate::model::node::{Node, NodeIter, Reference, ReferenceType, Target};
use crate::model::writer::Block;

pub struct Projector {
    header_level: usize,
    parent: String,
    refs_path: RefsPath,
    refs_extension: String,
    format: Format,
}

impl Projector {
    pub fn project<'a>(
        iter: impl NodeIter<'a>,
        parent: &str,
        refs_path: RefsPath,
        refs_extension: &str,
        format: Format,
    ) -> Vec<Block> {
        Projector {
            header_level: 0,
            parent: parent.to_string(),
            refs_path,
            refs_extension: refs_extension.to_string(),
            format,
        }
        .project_node(iter)
    }

    pub fn resolve(
        parent: &str,
        refs_path: RefsPath,
        refs_extension: &str,
        format: Format,
        inlines: Inlines,
    ) -> Inlines {
        Projector {
            header_level: 0,
            parent: parent.to_string(),
            refs_path,
            refs_extension: refs_extension.to_string(),
            format,
        }
        .resolve_inlines(inlines)
    }

    fn with(&self, header_level: usize) -> Projector {
        Projector {
            header_level,
            parent: self.parent.clone(),
            refs_path: self.refs_path,
            refs_extension: self.refs_extension.clone(),
            format: self.format,
        }
    }

    fn reference_url(&self, reference: &Reference) -> String {
        match (&reference.target, reference.reference_type) {
            (Target::Path { key, fragment }, ReferenceType::Regular) => {
                let base = key.document_link_url(
                    &self.parent,
                    self.refs_path,
                    &self.refs_extension,
                    self.format,
                );
                match fragment {
                    Some(fragment) => format!("{base}#{fragment}"),
                    None => base,
                }
            }
            (target, _) => reference
                .display_url
                .clone()
                .unwrap_or_else(|| target.unresolved_url()),
        }
    }

    fn resolve_inlines(&self, inlines: Inlines) -> Inlines {
        inlines
            .into_iter()
            .map(|i| self.resolve_inline(i))
            .collect()
    }

    fn resolve_inline(&self, inline: Inline) -> Inline {
        match inline {
            Inline::Reference(reference) => {
                let url = self.reference_url(&reference);
                let inlines = match reference.reference_type {
                    ReferenceType::WikiLink => vec![],
                    _ => self.resolve_inlines(reference.inlines),
                };
                Inline::Link(
                    url,
                    String::default(),
                    reference.reference_type.to_link_type(),
                    inlines,
                )
            }
            Inline::Emph(v) => Inline::Emph(self.resolve_inlines(v)),
            Inline::Strong(v) => Inline::Strong(self.resolve_inlines(v)),
            Inline::Strikeout(v) => Inline::Strikeout(self.resolve_inlines(v)),
            Inline::Underline(v) => Inline::Underline(self.resolve_inlines(v)),
            Inline::Superscript(v) => Inline::Superscript(self.resolve_inlines(v)),
            Inline::Subscript(v) => Inline::Subscript(self.resolve_inlines(v)),
            Inline::SmallCaps(v) => Inline::SmallCaps(self.resolve_inlines(v)),
            Inline::Image(url, title, link_type, v) => {
                Inline::Image(url, title, link_type, self.resolve_inlines(v))
            }
            Inline::Link(url, title, lt, v) => {
                Inline::Link(url, title, lt, self.resolve_inlines(v))
            }
            other => other,
        }
    }

    fn project_node<'a>(&self, iter: impl NodeIter<'a>) -> Vec<Block> {
        let mut blocks = vec![];
        let mut cursor = Some(iter);

        while let Some(iter) = cursor {
            let Some(node) = iter.node() else { break };

            match node {
                Node::Document(_, frontmatter) => {
                    if let Some(mapping) = frontmatter {
                        blocks.push(Block::Frontmatter(mapping.clone()));
                    }
                    if let Some(child) = iter.child() {
                        blocks.extend(self.with(self.header_level).project_node(child));
                    }
                }
                Node::Section(step, _) => {
                    let level = self.header_level + step as usize;
                    blocks.push(Block::Header(
                        level.min(u8::MAX as usize) as u8,
                        self.resolve_inlines(iter.inlines()),
                    ));

                    if let Some(child) = iter.child() {
                        blocks.extend(self.with(level).project_node(child));
                    }
                }
                Node::Quote() => {
                    if let Some(child) = iter.child() {
                        blocks.push(Block::BlockQuote(self.with(0).project_node(child)));
                    }
                }
                Node::Footnote(label) => {
                    let children = iter
                        .child()
                        .map(|child| self.with(0).project_node(child))
                        .unwrap_or_default();
                    blocks.push(Block::FootnoteDefinition(label, children));
                }
                Node::BulletList() => {
                    if let Some(child) = iter.child() {
                        blocks.push(Block::BulletList(self.with(0).project_list_item(child)));
                    }
                }
                Node::OrderedList(start) => {
                    if let Some(child) = iter.child() {
                        blocks.push(Block::OrderedList(
                            start,
                            self.with(0).project_list_item(child),
                        ));
                    }
                }
                Node::Leaf(_) => {
                    blocks.push(Block::Para(self.resolve_inlines(iter.inlines())));
                }
                Node::Item(checked, _) => {
                    let inlines = prepend_checkbox(checked, self.resolve_inlines(iter.inlines()));
                    blocks.push(Block::Para(inlines));

                    if let Some(child) = iter.child() {
                        blocks.extend(self.with(self.header_level).project_node(child));
                    }
                }
                Node::Raw(lang, content) if lang.as_deref() == Some(UNPARSED_FRONTMATTER) => {
                    blocks.push(Block::RawBlock(UNPARSED_FRONTMATTER.to_string(), content));
                }
                Node::Raw(_, _) => {
                    blocks.push(Block::CodeBlock(
                        iter.lang(),
                        iter.content().unwrap_or_default(),
                    ));
                }
                Node::HorizontalRule() => {
                    blocks.push(Block::HorizontalRule);
                }
                Node::Comment(text) => {
                    blocks.push(Block::Comment(text));
                }
                Node::Html(text) => {
                    blocks.push(Block::Html(text));
                }
                Node::Reference(reference) => {
                    let reference_type = reference.reference_type;
                    let inlines = match reference_type {
                        ReferenceType::Regular | ReferenceType::WikiLinkPiped => {
                            self.resolve_inlines(iter.inlines())
                        }
                        ReferenceType::WikiLink => vec![],
                    };

                    let url = self.reference_url(&reference);

                    let link = Inline::Link(
                        url,
                        String::default(),
                        reference_type.to_link_type(),
                        inlines,
                    );

                    let mut para = vec![link];
                    for comment in reference.comments {
                        para.push(Inline::Space);
                        para.push(Inline::Comment(comment));
                    }
                    blocks.push(Block::Para(para));
                }
                Node::Table(_) => {
                    blocks.push(Block::Table(
                        iter.table_header()
                            .unwrap_or_default()
                            .into_iter()
                            .map(|cell| self.resolve_inlines(cell))
                            .collect(),
                        iter.table_alignment().unwrap_or_default(),
                        iter.table_rows()
                            .unwrap_or_default()
                            .into_iter()
                            .map(|row| {
                                row.into_iter()
                                    .map(|cell| self.resolve_inlines(cell))
                                    .collect()
                            })
                            .collect(),
                    ));
                }
            }

            cursor = iter.next();
        }

        blocks
    }

    fn project_list_item<'a>(&self, iter: impl NodeIter<'a>) -> Vec<Vec<Block>> {
        let mut items: Vec<Vec<Block>> = vec![];
        let mut cursor = Some(iter);

        while let Some(iter) = cursor {
            if iter.node().is_none() {
                break;
            }

            let inlines = if iter.is_item() {
                prepend_checkbox(iter.item_checked(), self.resolve_inlines(iter.inlines()))
            } else {
                self.resolve_inlines(iter.inlines())
            };

            if inlines.is_empty() && iter.child().is_some() {
                items.push(vec![]);
            } else if iter.child().map(|n| n.is_leaf()).unwrap_or(false) {
                items.push(vec![Block::Para(inlines)]);
            } else {
                items.push(vec![Block::Plain(inlines)]);
            }

            if let Some(sub_list) = iter.child().map(|child| self.with(0).project_node(child)) {
                sub_list
                    .iter()
                    .for_each(|item| items.last_mut().unwrap().push(item.clone()))
            }

            cursor = iter.next();
        }

        items
    }
}
