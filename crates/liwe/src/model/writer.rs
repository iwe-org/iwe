use crate::model::frontmatter::UNPARSED_FRONTMATTER;
use serde_yaml::Mapping;

use crate::markdown::writer::CmarkTableWriter;
use crate::model::config::{FormattingOptions, MarkdownOptions};
use crate::model::node::ColumnAlignment;
use crate::model::{Lang, Level};

use super::inline::{
    FootnoteLabels, Inlines, footnote_label_key, inlines_to_markdown,
    inlines_to_markdown_with_labels, wrap_inlines,
};

pub type Blocks = Vec<Block>;

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Frontmatter(Mapping),
    Plain(Inlines),
    Para(Inlines),
    LineBlock(Vec<Inlines>),
    CodeBlock(Option<Lang>, String),
    RawBlock(String, String),
    BlockQuote(Blocks),
    OrderedList(u64, Vec<Blocks>),
    BulletList(Vec<Blocks>),
    Header(Level, Inlines),
    HorizontalRule,
    Table(Vec<Inlines>, Vec<ColumnAlignment>, Vec<Vec<Inlines>>),
    Comment(String),
    Html(String),
    FootnoteDefinition(String, Blocks),
}

const FOOTNOTE_INDENT: usize = 4;

#[allow(dead_code)]
impl Block {
    fn is_sparce_list(&self) -> bool {
        match self {
            Block::BulletList(items) => items.iter().any(item_requires_blank_lines),
            Block::OrderedList(_, items) => items.iter().any(item_requires_blank_lines),
            _ => false,
        }
    }

    fn is_list(&self) -> bool {
        matches!(self, Block::BulletList(_) | Block::OrderedList(_, _))
    }

    fn is_paragraph(&self) -> bool {
        matches!(self, Block::Plain(_) | Block::Para(_))
    }

    fn requires_blank_line_separation(&self) -> bool {
        matches!(
            self,
            Block::CodeBlock(_, _)
                | Block::Table(_, _, _)
                | Block::BlockQuote(_)
                | Block::HorizontalRule
                | Block::Html(_)
                | Block::FootnoteDefinition(_, _)
        )
    }

    fn cannot_interrupt_paragraph(&self) -> bool {
        matches!(self, Block::OrderedList(start, _) if *start != 1)
    }

    pub(crate) fn is_frontmatter(&self) -> bool {
        match self {
            Block::Frontmatter(_) => true,
            Block::RawBlock(format, _) => format == UNPARSED_FRONTMATTER,
            _ => false,
        }
    }

    fn glues_to(&self, previous: &Block) -> bool {
        matches!(self, Block::Comment(_)) && !matches!(previous, Block::Html(_))
    }

    pub fn to_markdown(&self, options: &MarkdownOptions) -> String {
        self.to_markdown_indented(options, 0)
    }

    pub fn to_markdown_indented(&self, options: &MarkdownOptions, indent: usize) -> String {
        self.render_markdown(options, indent, 0, &FootnoteLabels::default())
    }

    fn render_markdown(
        &self,
        options: &MarkdownOptions,
        indent: usize,
        first_line_offset: usize,
        labels: &FootnoteLabels,
    ) -> String {
        match self {
            Block::Frontmatter(mapping) => {
                format!("---\n{}---\n", frontmatter_to_yaml(mapping))
            }
            Block::Plain(inlines) | Block::Para(inlines) => {
                format!(
                    "{}\n",
                    wrap_inlines(inlines, options, indent, first_line_offset, labels)
                )
            }
            Block::LineBlock(lines) => lines
                .iter()
                .map(|line| inlines_to_markdown(line, options))
                .collect::<Vec<String>>()
                .join("\n"),
            Block::CodeBlock(lang, text) => {
                let lang = lang.clone().filter(|lang| !lang.trim().is_empty());
                let configured = options.formatting.code_block_token_char();
                let token = if configured == '`' && lang.as_ref().is_some_and(|l| l.contains('`')) {
                    '~'
                } else {
                    configured
                };
                let count = options
                    .formatting
                    .code_block_token_count()
                    .max(longest_run(text, token) + 1);
                let fence = token.to_string().repeat(count);
                let body = code_block_body(text);
                match lang {
                    Some(lang) => format!("{}{}\n{}{}\n", fence, lang, body, fence),
                    None => format!("{}\n{}{}\n", fence, body, fence),
                }
            }
            Block::RawBlock(format, text) if format == UNPARSED_FRONTMATTER => {
                format!("{}\n", text.trim_end_matches('\n'))
            }
            Block::RawBlock(_, text) => text.clone(),
            Block::BlockQuote(blocks) => {
                join_sparce(blocks.iter().collect(), options, indent + 2, 0, labels)
                    .lines()
                    .map(|line| {
                        if line.trim().is_empty() {
                            ">".to_string()
                        } else {
                            format!("> {}", line)
                        }
                    })
                    .collect::<Vec<String>>()
                    .join("\n")
                    + "\n"
            }
            Block::OrderedList(start, items) => {
                let content_indent = options
                    .formatting
                    .ordered_list_content_indent()
                    .unwrap_or(0);
                let child_indent = indent
                    + ordered_prefix_indent(*start, items.len(), &options.formatting)
                        .max(content_indent);
                items
                    .iter()
                    .enumerate()
                    .map(|(n, item)| {
                        let num = if options.formatting.increment_ordered_list_bullets() {
                            start + n as u64
                        } else {
                            *start
                        };
                        left_pad_and_prefix_num(
                            &join_blocks(
                                item,
                                self.is_sparce_list(),
                                options,
                                child_indent,
                                labels,
                            ),
                            num,
                            options.formatting.ordered_list_token_char(),
                            content_indent,
                        )
                    })
                    .collect::<Vec<String>>()
                    .join(if self.is_sparce_list() { "\n" } else { "" })
            }
            Block::BulletList(items) => {
                let content_indent = options.formatting.bullet_list_content_indent().unwrap_or(0);
                let child_indent = indent
                    + (options.formatting.list_token().chars().count() + 1).max(content_indent);
                items
                    .iter()
                    .map(|item| {
                        left_pad_and_prefix(
                            &join_blocks(
                                item,
                                self.is_sparce_list(),
                                options,
                                child_indent,
                                labels,
                            ),
                            options.formatting.list_token(),
                            content_indent,
                        )
                    })
                    .collect::<Vec<String>>()
                    .join(if self.is_sparce_list() { "\n" } else { "" })
            }
            Block::Header(level, inlines) => {
                format!(
                    "{} {}\n",
                    "#".repeat((*level).min(6) as usize),
                    header_text_to_markdown(inlines, options, labels)
                )
            }
            Block::HorizontalRule => {
                let fmt = &options.formatting;
                format!("{}\n", fmt.rule_token().repeat(fmt.rule_token_count()))
            }
            Block::Table(_, _, _) => {
                let writer = CmarkTableWriter::new(options.clone(), labels.clone());
                writer.write(vec![self.clone()])
            }
            Block::Comment(text) => format!("<!--{}-->\n", text),
            Block::Html(text) => format!("{}\n", text),
            Block::FootnoteDefinition(label, blocks) => {
                let prefix = format!("[^{}]:", label);
                if blocks.is_empty() {
                    return format!("{}\n", prefix);
                }
                let offset = (prefix.chars().count() + 1).saturating_sub(FOOTNOTE_INDENT);
                let body = join_sparce(
                    blocks.iter().collect(),
                    options,
                    indent + FOOTNOTE_INDENT,
                    offset,
                    labels,
                );
                prefix_footnote_lines(&body, &prefix)
            }
        }
    }
}

fn prefix_footnote_lines(text: &str, prefix: &str) -> String {
    let mut result = String::new();
    for (n, line) in text.lines().enumerate() {
        if n == 0 {
            result.push_str(&format!("{} {}\n", prefix, line));
        } else if line.is_empty() {
            result.push('\n');
        } else {
            result.push_str(&format!("{}{}\n", " ".repeat(FOOTNOTE_INDENT), line));
        }
    }
    result
}

fn collect_footnote_labels<'a>(
    blocks: impl IntoIterator<Item = &'a Block>,
    labels: &mut FootnoteLabels,
) {
    for block in blocks {
        match block {
            Block::FootnoteDefinition(label, children) => {
                labels.insert(footnote_label_key(label));
                collect_footnote_labels(children, labels);
            }
            Block::BlockQuote(children) => collect_footnote_labels(children, labels),
            Block::OrderedList(_, items) | Block::BulletList(items) => {
                collect_footnote_labels(items.iter().flatten(), labels)
            }
            _ => {}
        }
    }
}

fn defined_footnote_labels<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> FootnoteLabels {
    let mut labels = FootnoteLabels::default();
    collect_footnote_labels(blocks, &mut labels);
    labels
}

pub(crate) fn code_block_body(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_string()
    } else {
        format!("{}\n", text)
    }
}

fn longest_run(text: &str, token: char) -> usize {
    let mut max_run = 0;
    let mut run = 0;
    for ch in text.chars() {
        if ch == token {
            run += 1;
            max_run = max_run.max(run);
        } else {
            run = 0;
        }
    }
    max_run
}

pub(crate) fn header_text_to_markdown(
    inlines: &Inlines,
    options: &MarkdownOptions,
    labels: &FootnoteLabels,
) -> String {
    escape_closing_hashes(inlines_to_markdown_with_labels(inlines, options, labels))
}

fn escape_closing_hashes(text: String) -> String {
    let start = text.rfind([' ', '\t']).map(|i| i + 1).unwrap_or(0);
    let last = &text[start..];
    if !last.is_empty() && last.bytes().all(|b| b == b'#') {
        format!("{}\\{}", &text[..start], last)
    } else {
        text
    }
}

fn ordered_prefix_indent(start: u64, item_count: usize, formatting: &FormattingOptions) -> usize {
    let last = if formatting.increment_ordered_list_bullets() {
        start + (item_count.max(1) as u64 - 1)
    } else {
        start
    };
    let prefix = format!("{}{}", last, formatting.ordered_list_token_char());
    prefix.len() + 1
}

fn left_pad_and_prefix(text: &str, list_token: &str, content_indent: usize) -> String {
    let token_width = list_token.chars().count();
    let pad = content_indent.max(token_width + 1);
    let mut result = String::new();
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() {
            result.push('\n');
        } else if n == 0 {
            result.push_str(&format!(
                "{}{}{}\n",
                list_token,
                " ".repeat(pad - token_width),
                line
            ));
        } else {
            result.push_str(&format!("{}{}\n", " ".repeat(pad), line));
        }
    }

    result
}

fn left_pad_and_prefix_num(
    text: &str,
    num: u64,
    ordered_list_token: char,
    content_indent: usize,
) -> String {
    let prefix = format!("{}{}", num, ordered_list_token);
    let prefix_width = prefix.chars().count();
    let pad = content_indent.max(prefix_width + 1);
    let mut result = String::new();
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() {
            result.push('\n');
        } else if n == 0 {
            result.push_str(&format!(
                "{}{}{}\n",
                prefix,
                " ".repeat(pad - prefix_width),
                line
            ));
        } else {
            result.push_str(&format!("{}{}\n", " ".repeat(pad), line));
        }
    }

    result
}

pub fn frontmatter_to_yaml(mapping: &Mapping) -> String {
    if mapping.is_empty() {
        return "{}\n".to_string();
    }
    serde_yaml::to_string(mapping).unwrap_or_default()
}

fn ensure_trailing_newline(s: String) -> String {
    if s.is_empty() || s.ends_with('\n') {
        s
    } else {
        s + "\n"
    }
}

pub fn blocks_to_markdown_and(blocks: &Blocks, sparce: bool, options: &MarkdownOptions) -> String {
    blocks_to_markdown_and_indented(blocks, sparce, options, 0)
}

fn item_requires_blank_lines(item: &Blocks) -> bool {
    item.iter().filter(|block| block.is_paragraph()).count() > 1
        || item
            .windows(2)
            .any(|pair| needs_blank_line_between(&pair[0], &pair[1]))
}

fn needs_blank_line_between(previous: &Block, next: &Block) -> bool {
    previous.requires_blank_line_separation()
        || next.requires_blank_line_separation()
        || (previous.is_paragraph() && next.cannot_interrupt_paragraph())
}

pub fn blocks_to_markdown_and_indented(
    blocks: &Blocks,
    sparce: bool,
    options: &MarkdownOptions,
    indent: usize,
) -> String {
    join_blocks(
        blocks,
        sparce,
        options,
        indent,
        &defined_footnote_labels(blocks),
    )
}

fn join_blocks(
    blocks: &Blocks,
    sparce: bool,
    options: &MarkdownOptions,
    indent: usize,
    labels: &FootnoteLabels,
) -> String {
    let rendered = blocks
        .iter()
        .map(|block| block.render_markdown(options, indent, 0, labels))
        .collect::<Vec<String>>();

    let mut result = String::new();
    for (i, text) in rendered.iter().enumerate() {
        if i > 0
            && !blocks[i].glues_to(&blocks[i - 1])
            && (sparce || needs_blank_line_between(&blocks[i - 1], &blocks[i]))
        {
            result.push('\n');
        }
        result.push_str(text);
    }

    ensure_trailing_newline(result)
}

pub fn blocks_to_markdown(blocks: &Blocks, options: &MarkdownOptions) -> String {
    let labels = defined_footnote_labels(blocks);
    ensure_trailing_newline(
        blocks
            .iter()
            .map(|block| block.render_markdown(options, 0, 0, &labels))
            .collect::<Vec<String>>()
            .join(""),
    )
}

pub fn blocks_to_markdown_sparce(blocks: &Blocks, options: &MarkdownOptions) -> String {
    blocks_to_markdown_sparce_indented(blocks, options, 0)
}

pub fn blocks_to_markdown_sparce_indented(
    blocks: &Blocks,
    options: &MarkdownOptions,
    indent: usize,
) -> String {
    join_sparce(
        blocks.iter().collect(),
        options,
        indent,
        0,
        &defined_footnote_labels(blocks),
    )
}

fn join_sparce(
    blocks: Vec<&Block>,
    options: &MarkdownOptions,
    indent: usize,
    first_line_offset: usize,
    labels: &FootnoteLabels,
) -> String {
    let mut result = String::new();
    let mut alternate = false;
    for (i, block) in blocks.iter().enumerate() {
        if i > 0 && !block.glues_to(blocks[i - 1]) {
            result.push('\n');
        }
        let offset = if i == 0 { first_line_offset } else { 0 };
        alternate = i > 0 && same_list_kind(blocks[i - 1], block) && !alternate;
        if alternate {
            result.push_str(&block.render_markdown(
                &alternate_list_tokens(options),
                indent,
                offset,
                labels,
            ));
        } else {
            result.push_str(&block.render_markdown(options, indent, offset, labels));
        }
    }
    ensure_trailing_newline(result)
}

pub(crate) fn same_list_kind(previous: &Block, block: &Block) -> bool {
    matches!(
        (previous, block),
        (Block::BulletList(_), Block::BulletList(_))
            | (Block::OrderedList(_, _), Block::OrderedList(_, _))
    )
}

fn alternate_list_tokens(options: &MarkdownOptions) -> MarkdownOptions {
    let mut alternate = options.clone();
    let bullet = if options.formatting.list_token_char() == '-' {
        "*"
    } else {
        "-"
    };
    let ordered = if options.formatting.ordered_list_token_char() == '.' {
        ")"
    } else {
        "."
    };
    alternate.formatting.list_token = Some(bullet.to_string());
    alternate.formatting.ordered_list_token = Some(ordered.to_string());
    alternate
}

pub fn blocks_to_markdown_sparce_skip_frontmatter(
    blocks: &Blocks,
    options: &MarkdownOptions,
) -> String {
    join_sparce(
        blocks
            .iter()
            .filter(|block| !block.is_frontmatter())
            .collect(),
        options,
        0,
        0,
        &defined_footnote_labels(blocks),
    )
}

#[cfg(test)]
pub mod tests {
    use crate::model::config::MarkdownOptions;
    use crate::model::inline::Inline;
    use crate::model::writer::{Block, blocks_to_markdown};
    use indoc::indoc;

    fn plain(text: &str) -> Block {
        Block::Plain(vec![Inline::Str(text.into())])
    }

    #[test]
    fn test_ordered_list_to_markdown() {
        let list = vec![Block::OrderedList(
            1,
            vec![
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
                vec![plain("item")],
            ],
        )];
        assert_eq!(
            indoc! {"
                1. item
                2. item
                3. item
                4. item
                5. item
                6. item
                7. item
                8. item
                9. item
                10. item
                "},
            blocks_to_markdown(&list, &MarkdownOptions::default()),
        );
    }

    #[test]
    fn test_ordered_list_with_para() {
        let list = vec![Block::OrderedList(
            1,
            vec![vec![plain("item1"), plain("para")]],
        )];
        assert_eq!(
            indoc! {"
                1. item1

                   para
                "},
            blocks_to_markdown(&list, &MarkdownOptions::default()),
        );
    }

    #[test]
    fn test_list_to_markdown() {
        let list = vec![Block::BulletList(vec![
            vec![plain("item1")],
            vec![plain("item2")],
        ])];
        assert_eq!(
            indoc! {"
                - item1
                - item2
                "},
            blocks_to_markdown(&list, &MarkdownOptions::default()),
        );
    }

    #[test]
    fn test_sub_list() {
        let list = vec![Block::BulletList(vec![vec![
            plain("item1"),
            Block::BulletList(vec![vec![plain("item2")]]),
        ]])];
        assert_eq!(
            indoc! {"
                - item1
                  - item2
                "},
            blocks_to_markdown(&list, &MarkdownOptions::default()),
        );
    }

    #[test]
    fn test_list_with_para() {
        let list = vec![Block::BulletList(vec![vec![plain("item1"), plain("para")]])];
        assert_eq!(
            indoc! {"
                - item1

                  para
                "},
            blocks_to_markdown(&list, &MarkdownOptions::default()),
        );
    }

    #[test]
    fn test_list_with_para2() {
        let list = vec![Block::BulletList(vec![
            vec![plain("item1"), plain("para1")],
            vec![plain("item2"), plain("para2")],
        ])];
        assert_eq!(
            indoc! {"
                - item1

                  para1

                - item2

                  para2
                "},
            blocks_to_markdown(&list, &MarkdownOptions::default()),
        );
    }

    #[test]
    fn test_sub_sub_list() {
        let list = vec![Block::BulletList(vec![vec![
            plain("item1"),
            Block::BulletList(vec![vec![
                plain("item2"),
                Block::BulletList(vec![vec![plain("item3")]]),
            ]]),
        ]])];
        assert_eq!(
            indoc! {"
                - item1
                  - item2
                    - item3
                "},
            blocks_to_markdown(&list, &MarkdownOptions::default()),
        );
    }
}
