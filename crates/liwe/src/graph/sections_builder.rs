use crate::model::frontmatter::UNPARSED_FRONTMATTER;
use crate::{
    graph::builder::GraphBuilder,
    model::{Key, LineRange, NodesMap, document::DocumentInline, reference::Target},
};
use itertools::Itertools;

use crate::model::document::DocumentBlock::{
    self, BlockQuote, BulletList, CodeBlock, Div, Header, HorizontalRule, OrderedList, Para, Plain,
    RawBlock,
};
use crate::model::document::DocumentBlocks;
use crate::model::inline::{FLATTENED_BLOCK, Inline, to_graph_inlines};

type Range = std::ops::Range<usize>;

pub struct SectionsBuilder<'a> {
    builder: &'a mut GraphBuilder<'a>,
    nodes_map: NodesMap,
    key: Key,
    allow_inclusions: bool,
    normalize_header_levels: bool,
    level: u8,
}

impl<'a> SectionsBuilder<'a> {
    pub fn nodes_map(&self) -> NodesMap {
        self.nodes_map.clone()
    }

    pub fn new(
        builder: &'a mut GraphBuilder<'a>,
        content: &DocumentBlocks,
        key: &Key,
        normalize_header_levels: bool,
    ) -> SectionsBuilder<'a> {
        SectionsBuilder::nested(builder, content, key, true, normalize_header_levels)
    }

    fn nested(
        builder: &'a mut GraphBuilder<'a>,
        content: &DocumentBlocks,
        key: &Key,
        allow_inclusions: bool,
        normalize_header_levels: bool,
    ) -> SectionsBuilder<'a> {
        let mut builder = SectionsBuilder {
            builder,
            nodes_map: vec![],
            key: key.clone(),
            allow_inclusions,
            normalize_header_levels,
            level: 0,
        };
        builder.process_blocks(0..content.len(), content);
        builder
    }

    pub fn process_blocks(&mut self, range: Range, content: &DocumentBlocks) {
        // 1. append all non-header blocks until first header
        // 2. take the rest and split into sections
        // 3. call process_sections for each section
        if range.is_empty() {
            return;
        }

        self.builder.set_insert(true);
        let first_header = first_header(range.clone(), content);
        let pre_header_range = range.start..first_header.unwrap_or(range.end);
        for i in pre_header_range.clone() {
            self.block(&content[i]);
        }

        let Some(first_header) = first_header else {
            return;
        };

        let ranges = ranges(
            sibling_header_positions(first_header..range.end, content),
            range.end,
        );

        for i in ranges {
            self.process_section(i, content);
        }
    }

    pub fn process_section(&mut self, range: Range, blocks: &DocumentBlocks) {
        // section always starts with a header
        // 1. append the header
        // 2. call process_blocks for the rest

        if range.is_empty() {
            return;
        }

        let section_level = header_level(&blocks[range.start]).unwrap_or(0);
        let step = if self.normalize_header_levels {
            1
        } else {
            section_level.saturating_sub(self.level).max(1)
        };
        self.process_section_at(range, blocks, step, section_level);
    }

    fn process_list_item(&mut self, range: Range, blocks: &DocumentBlocks) {
        if range.is_empty() {
            return;
        }

        if starts_with_item_text(&blocks[range.start]) {
            self.process_section_at(range, blocks, 1, 0);
            return;
        }

        self.builder.section(vec![]);
        self.set_lines_range(blocks[range.start].line_range());

        let id = self.builder.id();
        let parent_level = self.level;
        self.level = 0;
        self.process_blocks(range, blocks);
        self.level = parent_level;
        self.builder.set_id(id)
    }

    fn process_section_at(
        &mut self,
        range: Range,
        blocks: &DocumentBlocks,
        step: u8,
        children_level: u8,
    ) {
        self.section_block(step, &blocks[range.start]);

        let id = self.builder.id();
        let parent_level = self.level;
        self.level = children_level;
        self.process_blocks(range.start + 1..range.end, blocks);
        self.level = parent_level;
        self.builder.set_id(id)
    }

    pub fn section_block(&mut self, step: u8, block: &DocumentBlock) {
        match block.clone() {
            Para(para) => {
                self.builder
                    .section(to_graph_inlines(&para.inlines, &self.key.parent()));
                self.set_lines_range(para.line_range);
            }
            Plain(plain) => {
                self.builder
                    .section(to_graph_inlines(&plain.inlines, &self.key.parent()));
                self.set_lines_range(plain.line_range);
            }
            Header(header) => {
                self.builder
                    .section_with_step(step, to_graph_inlines(&header.inlines, &self.key.parent()));
                self.set_lines_range(header.line_range);
            }
            Div(div) => {
                self.section_block(step, div.blocks.first().unwrap());
            }
            BulletList(list) => {
                for b in list.items.iter() {
                    self.process_list_item(0..b.len(), b);
                }
            }
            OrderedList(list) => {
                for b in list.items.iter() {
                    self.process_list_item(0..b.len(), b);
                }
            }
            _ => {
                self.builder.section(vec![Inline::RawInline(
                    FLATTENED_BLOCK.to_string(),
                    block.to_section_plain_text(),
                )]);
                self.set_lines_range(block.line_range());
            }
        };
    }

    pub fn block(&mut self, block: &DocumentBlock) {
        match block.clone() {
            CodeBlock(code_block) => {
                self.builder.raw(&code_block.text, code_block.lang);
                self.set_lines_range(code_block.line_range);
            }
            RawBlock(raw_block) if raw_block.format == "html" => {
                self.builder.html(raw_block.text.trim_end_matches('\n'));
                self.set_lines_range(raw_block.line_range);
            }
            RawBlock(raw_block) if raw_block.format == UNPARSED_FRONTMATTER => {
                self.builder.raw(&raw_block.text, Some(raw_block.format));
                self.set_lines_range(raw_block.line_range);
            }
            RawBlock(raw_block) => {
                self.builder
                    .raw(&raw_block.text, Some(format!("={}", raw_block.format)));
                self.set_lines_range(raw_block.line_range);
            }
            Plain(plain) => {
                self.builder
                    .leaf(to_graph_inlines(&plain.inlines, &self.key.parent()));
                self.set_lines_range(plain.line_range);
            }
            Para(para) => {
                if self.allow_inclusions && block.is_ref() {
                    let ref_type = block.ref_type().unwrap();
                    let url = block.url().unwrap();
                    let target = Target::from_document_link(&url, &self.key.parent(), ref_type);
                    let inlines = block
                        .ref_inlines()
                        .map(|inlines| to_graph_inlines(inlines, &self.key.parent()))
                        .unwrap_or_default();
                    let comments = para
                        .inlines
                        .iter()
                        .filter_map(|inline| match inline {
                            DocumentInline::Comment(text) => Some(text.clone()),
                            _ => None,
                        })
                        .collect();
                    self.builder
                        .reference_with_inlines(target, inlines, ref_type, comments)
                } else {
                    self.builder
                        .leaf(to_graph_inlines(&para.inlines, &self.key.parent()))
                }
                self.set_lines_range(para.line_range);
            }
            BulletList(list) => {
                self.builder.bullet_list();
                self.set_lines_range(list.line_range.clone());
                self.builder.set_insert(true);
                let id = self.builder.id();

                for b in list.items.iter() {
                    self.process_list_item(0..b.len(), b);
                }

                self.builder.set_id(id);
            }
            OrderedList(list) => {
                self.builder.ordered_list(list.start);
                self.set_lines_range(list.line_range.clone());
                self.builder.set_insert(true);
                let id = self.builder.id();

                for b in list.items.iter() {
                    self.process_list_item(0..b.len(), b);
                }

                self.builder.set_id(id);
            }
            BlockQuote(quote) => {
                self.builder.quote();
                self.set_lines_range(quote.line_range);
                let id = self.builder.id();
                SectionsBuilder::nested(
                    &mut self.builder.child_builder(id),
                    &quote.blocks,
                    &self.key,
                    self.allow_inclusions,
                    self.normalize_header_levels,
                );
            }
            DocumentBlock::FootnoteDefinition(definition) => {
                self.builder.footnote(&definition.label);
                self.set_lines_range(definition.line_range);
                let id = self.builder.id();
                SectionsBuilder::nested(
                    &mut self.builder.child_builder(id),
                    &definition.blocks,
                    &self.key,
                    false,
                    self.normalize_header_levels,
                );
            }
            HorizontalRule(rule) => {
                self.builder.horizontal_rule();
                self.set_lines_range(rule.line_range);
            }
            DocumentBlock::Comment(comment) => {
                self.builder.comment(&comment.text);
                self.set_lines_range(comment.line_range);
            }
            DocumentBlock::Html(html) => {
                self.builder.html(&html.text);
                self.set_lines_range(html.line_range);
            }
            Div(div) => {
                self.section_block(1, div.blocks.first().unwrap());
            }
            Header(_) => {
                panic!("Unexpected block type, headers should be process outside of this block")
            }
            DocumentBlock::Table(table) => {
                let header = table
                    .header
                    .iter()
                    .map(|cell| to_graph_inlines(cell, &self.key.parent()))
                    .map(|inlines| self.builder.add_line(inlines))
                    .collect_vec();

                let rows = table
                    .rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|cell| to_graph_inlines(cell, &self.key.parent()))
                            .map(|inlines| self.builder.add_line(inlines))
                            .collect_vec()
                    })
                    .collect_vec();

                self.builder.table(header, table.alignment, rows);
                self.set_lines_range(table.line_range);
            }
        };
    }

    fn set_lines_range(&mut self, line_range: LineRange) {
        self.nodes_map.push((self.builder.node().id(), line_range));
    }
}

fn ranges(positions: Vec<usize>, end: usize) -> Vec<Range> {
    let mut ranges: Vec<Range> = vec![];

    if positions.is_empty() {
        return vec![];
    }

    for i in 0..positions.len() - 1 {
        ranges.push(positions[i]..positions[i + 1]);
    }
    if positions[positions.len() - 1] < end {
        ranges.push(positions[positions.len() - 1]..end);
    }
    ranges
}

fn starts_with_item_text(block: &DocumentBlock) -> bool {
    matches!(block, Para(_) | Plain(_) | Div(_))
}

fn header_level(block: &DocumentBlock) -> Option<u8> {
    match block {
        Header(header) => Some(header.level),
        Div(div) => div.blocks.first().and_then(header_level),
        _ => None,
    }
}

fn sibling_header_positions(range: Range, content: &DocumentBlocks) -> Vec<usize> {
    let mut positions = vec![];
    let mut current_level = None;
    for i in range {
        if let Header(header) = &content[i]
            && current_level.is_none_or(|level| header.level <= level)
        {
            positions.push(i);
            current_level = Some(header.level);
        }
    }
    positions
}

pub fn first_header(range: Range, content: &DocumentBlocks) -> Option<usize> {
    range.into_iter().find(|i| matches!(content[*i], Header(_)))
}

#[cfg(test)]
mod test {
    use indoc::indoc;

    use crate::{graph::Graph, markdown::MarkdownReader, model::LineRange, model::inline::Inline};

    use crate::model::Key;

    #[test]
    pub fn code_block_no_lang() {
        assert_eq(
            Graph::with(|graph| {
                graph.build_key(&"key".into()).raw("code\n", None);
            }),
            indoc! {"
            ```
            code
            ```
            "},
        )
    }

    #[test]
    pub fn code_block_with_lang() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .raw("code\n", Some("lang".to_string()));
            }),
            indoc! {"
            ``` lang
            code
            ```
            "},
        )
    }

    #[test]
    pub fn header2() {
        assert_eq(
            Graph::with(|graph| {
                graph.build_key(&"key".into()).section_text("header");
            }),
            indoc! {"
            # header
            "},
        )
    }

    #[test]
    pub fn sub_header_section() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .section_text_and("header", |s| {
                        s.section_text("sub-header");
                    });
            }),
            indoc! {"
            # header

            ## sub-header
            "},
        )
    }

    #[test]
    pub fn sub_header_and_header_after() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .section_text_and("header", |s| {
                        s.section_text("sub-header");
                    })
                    .section_text("header-2");
            }),
            indoc! {"
            # header

            ## sub-header

            # header-2
            "},
        )
    }

    #[test]
    pub fn headers_level_normalization() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .section_text_and("header", |s| {
                        s.section_with_step(2, Inline::from_string("sub-header"));
                    })
                    .section_text("header-2");
            }),
            indoc! {"
            # header

            ### sub-header

            # header-2
            "},
        )
    }

    #[test]
    pub fn headers_at_top_level() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .section_text_and("header", |s| {
                        s.leaf_text("item");
                    })
                    .section_text("header-2");
            }),
            indoc! {"
            # header

            item

            # header-2
            "},
        )
    }

    #[test]
    pub fn sub_header_before_top_level_header() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .section_with_step(2, Inline::from_string("header"))
                    .section_text("header-2");
            }),
            indoc! {"
            ## header

            # header-2
            "},
        )
    }

    #[test]
    pub fn header_nests_under_nearest_shallower_header() {
        assert_eq(
            Graph::with(|graph| {
                graph
                    .build_key(&"key".into())
                    .section_text_and("header", |s| {
                        s.section_with_step(2, Inline::from_string("sub-header"))
                            .section_text_and("sub-header-2", |s| {
                                s.section_text("sub-sub-header");
                            });
                    });
            }),
            indoc! {"
            # header

            ### sub-header

            ## sub-header-2

            ### sub-sub-header
            "},
        )
    }

    #[test]
    pub fn list_item_item() {
        assert_eq(
            Graph::with(|graph| {
                graph.build_key(&"key".into()).bullet_list_and(|l| {
                    l.section_text("item-1");
                });
            }),
            indoc! {"
            - item-1
            "},
        )
    }

    #[test]
    pub fn two_items_list() {
        assert_eq(
            Graph::with(|graph| {
                graph.build_key(&"key".into()).bullet_list_and(|l| {
                    l.section_text("item-1").section_text("item-2");
                });
            }),
            indoc! {"
            - item-1
            - item-2
            "},
        )
    }

    #[test]
    pub fn header_position() {
        assert_position_eq(
            indoc! {"
            # header
            "},
            1,
            0..1,
        )
    }

    #[test]
    pub fn para_position() {
        assert_position_eq(
            indoc! {"
            para
            "},
            1,
            0..1,
        )
    }

    #[test]
    pub fn header_2_position() {
        assert_position_eq(
            indoc! {"
            # header

            # header
            "},
            2,
            2..3,
        )
    }

    #[test]
    pub fn para_in_header_position() {
        assert_position_eq(
            indoc! {"
            # header

            para
            "},
            2,
            2..3,
        )
    }

    #[test]
    pub fn multiline_para() {
        assert_position_eq(
            indoc! {"
            para
            para 2
            "},
            1,
            0..2,
        )
    }

    #[test]
    pub fn multiline_code() {
        assert_position_eq(
            indoc! {"
            ``` lang
            code
            code 2
            ```
            "},
            1,
            0..3,
        )
    }

    #[test]
    pub fn multiline_list() {
        assert_position_eq(
            indoc! {"
            - item
            - item-2
            "},
            2,
            0..1,
        );
        assert_position_eq(
            indoc! {"
            - item
            - item-2
            "},
            3,
            1..2,
        );
    }

    #[test]
    pub fn multiline_list_nested() {
        assert_position_eq(
            indoc! {"
            - item
              - item-2
            "},
            4,
            1..2,
        );
    }

    fn assert_eq(expected: Graph, actual: &str) {
        let mut actual_graph = Graph::new();
        actual_graph.from_markdown(Key::name("key"), actual, MarkdownReader::new());

        assert_eq!(expected, actual_graph);
    }

    fn assert_position_eq(actual: &str, node_index: usize, range: LineRange) {
        let mut actual_graph = Graph::new();
        actual_graph.from_markdown(Key::name("key"), actual, MarkdownReader::new());

        let nodes_map = actual_graph
            .nodes_map
            .get(&Key::name("key"))
            .expect("to have nodes map");
        let (node_id, _) = nodes_map[node_index - 1];

        assert_eq!(
            range,
            actual_graph
                .node_line_range(node_id)
                .expect("to have a range")
        );
    }

    // List structure

    // - item
    // - item
    // [ [Palin], [Plain] ]

    // - item
    //   - item
    //   - item
    // [ [Plain, BulletList( [ [Plain], [Plain] ] ) ] ]

    // - item
    //   - item
    // [ [Plain, BulletList( [ [Plain] ] ) ] ]

    // - item
    //   - item
    //     - item
    // [ [Plain, BulletList( [[Plain, BulletList( [[Plain]] ) ] ] ) ] ]

    // - item 1
    //   - sub item 1
    // - item 2
    //   - sub item 2
    // [ [Plain, BulletList([[Plain]])], [Plain, BulletList([[Plain]])]]
}
