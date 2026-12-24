use chrono::Locale;
use diwe::config::Format;
use diwe::config::LinkType as ConfigLinkType;
use diwe::config::RefsPath;
use diwe::config::WikiLinkPath;
use liwe::model::Key;
use liwe::model::key_index::KeyIndex;
use liwe::operations::{Changes, KeyFormatContext, ensure_unique_key, render_key_template};

use super::{Action, ActionContext, ActionProvider};
use crate::router::server::extensions::utf16_to_byte_offset;

pub struct LinkAction {
    pub title: String,
    pub identifier: String,
    pub link_type: Option<ConfigLinkType>,
    pub key_template: String,
    pub key_date_format: String,
    pub locale: Locale,
}

impl LinkAction {
    fn format_target_key(
        &self,
        context: &impl ActionContext,
        id: &str,
        source_key: &Key,
        line: usize,
        word: &str,
    ) -> Key {
        let parent_title = context
            .get_node_id_at(source_key, line)
            .and_then(|node_id| {
                let tree = context.collect(source_key);
                tree.enclosing_section_id(node_id)
                    .and_then(|section_id| tree.find_id(section_id))
                    .map(|section| section.node.plain_text())
            })
            .or_else(|| context.get_ref_text(source_key));

        let fmt_ctx = KeyFormatContext {
            id,
            title: word.to_string(),
            parent_title,
            parent_key: Some(source_key.parent()),
            source_key,
            source_title: context.get_ref_text(source_key),
        };

        let relative_key = render_key_template(
            &self.key_template,
            &self.key_date_format,
            self.locale,
            &fmt_ctx,
            context.now(),
        );

        ensure_unique_key(
            Key::combine(&source_key.parent(), &relative_key),
            context.graph(),
        )
    }

    fn extract_selected_text(
        line_text: &str,
        start_byte: usize,
        end_byte: usize,
    ) -> Option<(String, usize, usize)> {
        if start_byte < end_byte && end_byte <= line_text.len() {
            let text = line_text[start_byte..end_byte].to_string();
            (!text.trim().is_empty()).then_some((text, start_byte, end_byte))
        } else {
            None
        }
    }

    fn extract_word_at_cursor(
        line_text: &str,
        cursor_byte: usize,
    ) -> Option<(String, usize, usize)> {
        (cursor_byte <= line_text.len()).then(|| {
            let bytes = line_text.as_bytes();

            let start = (0..cursor_byte)
                .rev()
                .take_while(|&i| Self::is_word_char(bytes[i]))
                .last()
                .unwrap_or(cursor_byte);

            let end = (cursor_byte..bytes.len())
                .take_while(|&i| Self::is_word_char(bytes[i]))
                .last()
                .map(|i| i + 1)
                .unwrap_or(cursor_byte);

            (start != end)
                .then(|| line_text[start..end].to_string())
                .filter(|word| !word.trim().is_empty())
                .map(|word| (word, start, end))
        })?
    }

    fn is_word_char(c: u8) -> bool {
        c.is_ascii_alphanumeric() || c == b'_' || c == b'-' || (c >= 128)
    }

    #[allow(clippy::too_many_arguments)]
    fn replace_word_with_link(
        line_text: &str,
        word: &str,
        start_byte: usize,
        end_byte: usize,
        new_key: &Key,
        link_type: Option<&ConfigLinkType>,
        key_index: &KeyIndex,
        wiki_link_path: WikiLinkPath,
        relative_to: &str,
        refs_extension: &str,
        refs_path: RefsPath,
        format: Format,
    ) -> String {
        let link_text = match link_type {
            Some(ConfigLinkType::WikiLink) => {
                format!("[[{}]]", key_index.wiki_target(new_key, wiki_link_path))
            }
            Some(ConfigLinkType::Markdown) | None => {
                format!(
                    "[{}]({})",
                    word,
                    new_key.document_link_url(relative_to, refs_path, refs_extension, format)
                )
            }
        };

        format!(
            "{}{}{}",
            &line_text[..start_byte],
            link_text,
            &line_text[end_byte..]
        )
    }
}

impl ActionProvider for LinkAction {
    fn identifier(&self) -> String {
        format!("custom.{}", self.identifier)
    }

    fn action(
        &self,
        key: super::Key,
        selection: super::TextRange,
        context: impl ActionContext,
    ) -> Option<Action> {
        (selection.start.line == selection.end.line).then(|| {
            let document = context.get_document_markdown(&key)?;
            let lines: Vec<&str> = document.lines().collect();
            let target_line = selection.start.line as usize;

            let line_text = lines.get(target_line)?;

            let start_byte = utf16_to_byte_offset(line_text, selection.start.character)?;
            let end_byte = utf16_to_byte_offset(line_text, selection.end.character)?;
            let has_selection = start_byte != end_byte;

            if has_selection {
                Self::extract_selected_text(line_text, start_byte, end_byte)?;
            } else {
                Self::extract_word_at_cursor(line_text, start_byte)?;
            }

            Some(Action {
                title: self.title.clone(),
                identifier: self.identifier(),
                key: key.clone(),
                range: selection.clone(),
            })
        })?
    }

    fn changes(
        &self,
        key: super::Key,
        selection: super::TextRange,
        context: impl ActionContext,
    ) -> Option<Changes> {
        (selection.start.line == selection.end.line).then(|| {
            let document = context.get_document_markdown(&key)?;
            let lines: Vec<&str> = document.lines().collect();
            let target_line = selection.start.line as usize;

            let line_text = lines.get(target_line)?;

            let start_byte = utf16_to_byte_offset(line_text, selection.start.character)?;
            let end_byte = utf16_to_byte_offset(line_text, selection.end.character)?;
            let has_selection = start_byte != end_byte;

            let (word, start, end) = if has_selection {
                Self::extract_selected_text(line_text, start_byte, end_byte)?
            } else {
                Self::extract_word_at_cursor(line_text, start_byte)?
            };

            let id = context
                .unique_ids(&key.parent(), 1)
                .first()
                .expect("to have one")
                .to_string();
            let new_key = self.format_target_key(&context, &id, &key, target_line, &word);

            let new_markdown = format!("# {}\n", word);

            let key_index = KeyIndex::build(
                context
                    .graph()
                    .keys()
                    .iter()
                    .chain(std::iter::once(&new_key)),
            );

            let format_options = context.graph().format_options();
            let link_type = match format_options.format() {
                Format::Djot => None,
                Format::Markdown => self.link_type.as_ref(),
            };
            let updated_line = Self::replace_word_with_link(
                line_text,
                &word,
                start,
                end,
                &new_key,
                link_type,
                &key_index,
                format_options.markdown_options().wiki_link_path,
                &key.parent(),
                format_options.refs_extension(),
                format_options.refs_path(),
                format_options.format(),
            );

            let updated_markdown = lines
                .iter()
                .enumerate()
                .map(|(i, &line)| {
                    if i == target_line {
                        updated_line.as_str()
                    } else {
                        line
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
                + "\n";

            Some(
                Changes::new()
                    .create(new_key, new_markdown)
                    .update(key, updated_markdown),
            )
        })?
    }
}
