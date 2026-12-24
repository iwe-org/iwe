use actions::{ActionContext, ActionProvider, all_action_types};
use diwe::config::{Command, Configuration, FormatOptions, MarkdownOptions};
use diwe::fs::{key_escapes_workspace, read_md_file};
use itertools::Itertools;
use liwe::collation::TitleCollator;
use liwe::model::inline::footnote_labels_match;
use liwe::model::node::{Node, NodeIter};
use liwe::{
    graph::{DatabaseContext, Graph, GraphContext},
    model::{
        Key, NodeId, is_ref_url,
        node::NodePointer,
        reference::{ReferenceType, Target},
        tree::Tree,
    },
    operations::rename,
};
use lsp_server::ResponseError;
use lsp_types::*;
use std::collections::{HashMap, HashSet};
use std::time::SystemTime;

use super::{LspClient, ServerConfig};

pub enum DefinitionResult {
    Internal(GotoDefinitionResponse),
    External(String),
}

use self::base_path::BasePath;
use self::extensions::*;
use self::search::SearchIndex;

pub mod actions;
pub mod base_path;
pub mod extensions;
pub mod query;
pub mod search;

pub struct Server {
    base_path: BasePath,
    graph: Graph,
    lsp_client: LspClient,
    hierarchical_document_symbols: bool,
    configuration: Configuration,
    search_index: SearchIndex,
    search_index_dirty: bool,
    override_now: Option<SystemTime>,
    open_documents: HashSet<Key>,
    key_set_changed: bool,
}

impl Server {
    pub fn new(config: ServerConfig) -> Server {
        let graph = Graph::from_state(
            &config.state,
            config.sequential_ids.unwrap_or(false),
            config.configuration.format_options(),
            config
                .configuration
                .workspace
                .frontmatter_document_title
                .clone(),
        )
        .with_collator(TitleCollator::for_locale(
            config.configuration.workspace.locale.as_deref(),
        ))
        .with_sources(&config.state);
        Server {
            base_path: BasePath::from_path(&config.base_path, config.configuration.format),
            graph,
            lsp_client: config.lsp_client,
            hierarchical_document_symbols: config.hierarchical_document_symbols,
            configuration: config.configuration,
            search_index: SearchIndex::new(),
            search_index_dirty: true,
            override_now: config.override_now,
            open_documents: HashSet::new(),
            key_set_changed: false,
        }
    }

    pub fn take_key_set_changed(&mut self) -> bool {
        std::mem::take(&mut self.key_set_changed)
    }

    fn store_document(&mut self, key: Key, content: String) {
        self.key_set_changed |= !self.graph.has_key(&key);
        self.graph.update_document(key, content);
    }

    fn drop_document(&mut self, key: Key) {
        self.key_set_changed |= self.graph.has_key(&key);
        self.graph.remove_document(key);
    }
    pub fn graph(&self) -> impl DatabaseContext + '_ {
        &self.graph
    }

    pub fn search_index_is_dirty(&self) -> bool {
        self.search_index_dirty
    }

    pub fn search_index_rebuilds(&self) -> usize {
        self.search_index.rebuild_count()
    }

    pub fn refresh_search_index(&mut self) {
        if !self.search_index_dirty {
            return;
        }
        self.search_index
            .update(&self.graph, self.configuration.search_language());
        self.search_index_dirty = false;
    }

    pub fn apply_external_update(&mut self, key: Key) {
        if self.open_documents.contains(&key) {
            return;
        }
        self.reload_document_from_disk(key);
    }

    pub fn apply_external_removal(&mut self, key: Key) {
        if self.open_documents.contains(&key) {
            return;
        }
        self.reload_document_from_disk(key);
    }

    fn reload_document_from_disk(&mut self, key: Key) {
        let Some(path) = self.base_path.key_to_path(&key) else {
            return;
        };
        match read_md_file(&path) {
            Some(content) => {
                if self.graph.get_document(&key).as_deref() == Some(content.as_str()) {
                    return;
                }
                self.store_document(key, content);
            }
            None if !path.exists() && self.graph.get_document(&key).is_some() => {
                self.drop_document(key);
            }
            None => return,
        }
        self.search_index_dirty = true;
    }

    pub fn handle_did_open_text_document(&mut self, params: DidOpenTextDocumentParams) {
        let Some(key) = self.base_path.document_key(&params.text_document.uri) else {
            return;
        };
        self.open_documents.insert(key.clone());
        if self.graph.get_document(&key).as_deref() == Some(params.text_document.text.as_str()) {
            return;
        }
        self.store_document(key, params.text_document.text);
        self.search_index_dirty = true;
    }

    pub fn handle_did_close_text_document(&mut self, params: DidCloseTextDocumentParams) {
        let Some(key) = self.base_path.document_key(&params.text_document.uri) else {
            return;
        };
        self.open_documents.remove(&key);
        self.reload_document_from_disk(key);
    }

    fn resolve_link_key(&self, url: &str, relative_to: &str, reference_type: ReferenceType) -> Key {
        self.graph.target_key(&Target::from_document_link(
            url,
            relative_to,
            reference_type,
        ))
    }

    fn ref_type_at(&self, key: &Key, position: liwe::model::Position) -> ReferenceType {
        self.graph()
            .parser(key)
            .and_then(|parser| parser.link_at(position))
            .and_then(|link| link.ref_type())
            .unwrap_or(ReferenceType::Regular)
    }

    fn footnote_label_at(&self, key: &Key, position: liwe::model::Position) -> Option<String> {
        self.graph()
            .parser(key)
            .and_then(|parser| parser.footnote_label_at(position))
    }

    fn footnote_reference_label_at(
        &self,
        key: &Key,
        position: liwe::model::Position,
    ) -> Option<String> {
        self.graph()
            .parser(key)
            .and_then(|parser| parser.footnote_reference_at(position))
            .map(|reference| reference.label)
    }

    fn footnote_hover(&self, key: &Key, label: &str) -> Option<Hover> {
        let definition = (&self.graph)
            .collect(key)
            .footnote_definitions()
            .into_iter()
            .find(|definition| {
                definition
                    .footnote_label()
                    .is_some_and(|defined| footnote_labels_match(defined, label))
            })?;
        let content = Tree::new_generated(Node::Document(key.clone(), None), definition.children);
        let markdown = content
            .iter()
            .to_text(&key.parent(), self.graph.format_options());
        if markdown.trim().is_empty() {
            return None;
        }
        Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: markdown,
            }),
            range: None,
        })
    }

    pub fn handle_hover(&self, params: HoverParams) -> Option<Hover> {
        let key = params
            .text_document_position_params
            .text_document
            .uri
            .to_key(&self.base_path);
        let relative_to = key.parent();
        let position = params.text_document_position_params.position;

        if let Some(label) = self.footnote_reference_label_at(&key, position.to_model()) {
            return self.footnote_hover(&key, &label);
        }

        let url = self
            .graph()
            .parser(&key)
            .and_then(|parser| parser.url_at(position.to_model()))?;

        let url = url.split('#').next().unwrap_or(url.as_str());
        let url = url.split('?').next().unwrap_or(url);

        if url.is_empty() || !is_ref_url(url) {
            return None;
        }

        let reference_type = self.ref_type_at(&key, position.to_model());
        let target_key = self.resolve_link_key(url, &relative_to, reference_type);
        let markdown = self.graph.to_markdown_skip_frontmatter(&target_key);

        if markdown.trim().is_empty() {
            return None;
        }

        Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: markdown,
            }),
            range: None,
        })
    }

    pub fn handle_did_save_text_document(&mut self, params: DidSaveTextDocumentParams) {
        let Some(key) = self.base_path.document_key(&params.text_document.uri) else {
            return;
        };
        if let Some(text) = params.text {
            self.store_document(key, text);
            self.search_index_dirty = true;
        }
    }

    pub fn handle_did_change_text_document(&mut self, params: DidChangeTextDocumentParams) {
        let Some(key) = self.base_path.document_key(&params.text_document.uri) else {
            return;
        };
        let Some(content) = params.content_changes.last() else {
            return;
        };
        self.store_document(key, content.text.clone());
        self.search_index_dirty = true;
    }

    pub fn handle_did_change_watched_files(&mut self, params: DidChangeWatchedFilesParams) {
        for change in params.changes {
            match change.typ {
                FileChangeType::DELETED => {
                    if let Some(key) = self.base_path.document_key(&change.uri) {
                        self.apply_external_removal(key);
                    }
                }
                FileChangeType::CREATED => {}
                FileChangeType::CHANGED => {}
                _ => {}
            }
        }
    }

    pub fn handle_link_completion(
        &self,
        params: CompletionParams,
        completion_context: &LinkCompletionContext,
    ) -> Vec<CompletionItem> {
        let current_key = params
            .text_document_position
            .text_document
            .uri
            .to_key(&self.base_path);

        let key_index = self.graph.key_index();

        let mut items = query::all_keys(&self.graph)
            .iter()
            .map(|m| {
                m.key.to_completion(
                    &current_key.parent(),
                    &self.graph,
                    &self.configuration.completion,
                    &self.base_path,
                    completion_context,
                    key_index,
                )
            })
            .collect_vec();
        self.graph
            .collator()
            .sort_by_text(&mut items, |item| item.label.as_str());
        items
    }

    pub fn handle_completion(&self, params: CompletionParams) -> CompletionResponse {
        let min_length = self.configuration.completion.min_prefix_length.unwrap_or(0);

        let position = params.text_document_position.position;
        let key = params
            .text_document_position
            .text_document
            .uri
            .to_key(&self.base_path);

        if let Some(items) = self.footnote_completion(&key, &params) {
            return CompletionResponse::List(CompletionList {
                is_incomplete: false,
                items,
            });
        }

        let (bracket_prefix, query_len, replace_start_char, trailing_close) = self
            .graph
            .get_document(&key)
            .and_then(|content| {
                let line = content.lines().nth(position.line as usize)?;
                let cursor_byte = utf16_to_byte_offset(line, position.character)
                    .unwrap_or_else(|| line.len())
                    .min(line.len());
                let before_cursor = &line[..cursor_byte];
                let after_cursor = &line[cursor_byte..];
                let word = before_cursor
                    .split(char::is_whitespace)
                    .next_back()
                    .unwrap_or("");
                let word = match word.rfind('[') {
                    Some(open) if word[..open].ends_with('[') => &word[open - 1..],
                    Some(open) => &word[open..],
                    None => word,
                };
                let (bracket, query) = if let Some(rest) = word.strip_prefix("[[") {
                    ("[[", rest)
                } else if let Some(rest) = word.strip_prefix('[') {
                    ("[", rest)
                } else {
                    ("", word)
                };
                let trailing = match bracket {
                    "[[" if after_cursor.starts_with("]]") => 2u32,
                    "[" if after_cursor.starts_with(']') => 1u32,
                    _ => 0,
                };
                let word_start_byte = cursor_byte - word.len();
                let word_start_char =
                    byte_to_utf16_offset(line, word_start_byte).unwrap_or(position.character);
                Some((bracket.to_string(), query.len(), word_start_char, trailing))
            })
            .unwrap_or((String::new(), 0, position.character, 0));

        if min_length > 0 && query_len < min_length {
            return CompletionResponse::List(CompletionList {
                is_incomplete: false,
                items: vec![],
            });
        }

        let completion_context = LinkCompletionContext {
            bracket_prefix,
            replace_range: Range::new(
                Position::new(position.line, replace_start_char),
                Position::new(position.line, position.character + trailing_close),
            ),
        };

        CompletionResponse::List(CompletionList {
            is_incomplete: false,
            items: self.handle_link_completion(params, &completion_context),
        })
    }

    fn footnote_completion(
        &self,
        key: &Key,
        params: &CompletionParams,
    ) -> Option<Vec<CompletionItem>> {
        let position = params.text_document_position.position;
        let content = self.graph.get_document(key)?;
        let line = content.lines().nth(position.line as usize).unwrap_or("");
        let cursor_byte = utf16_to_byte_offset(line, position.character)
            .unwrap_or(line.len())
            .min(line.len());
        let before_cursor = &line[..cursor_byte];
        let after_cursor = &line[cursor_byte..];
        let triggered_by_caret = params
            .context
            .as_ref()
            .and_then(|context| context.trigger_character.as_deref())
            == Some("^");
        let Some(open) = before_cursor.rfind("[^") else {
            return triggered_by_caret.then(Vec::new);
        };
        let query = &before_cursor[open + 2..];
        if query.contains(|c: char| c.is_whitespace() || c == ']' || c == '[') {
            return triggered_by_caret.then(Vec::new);
        }
        let start = byte_to_utf16_offset(line, open).unwrap_or(position.character);
        let trailing = if after_cursor.starts_with(']') { 1 } else { 0 };
        let range = Range::new(
            Position::new(position.line, start),
            Position::new(position.line, position.character + trailing),
        );
        let definitions = self
            .graph()
            .parser(key)
            .map(|parser| parser.footnote_definitions())
            .unwrap_or_default();
        Some(
            definitions
                .into_iter()
                .map(|definition| CompletionItem {
                    label: definition.label.clone(),
                    detail: Some(definition.first_line()).filter(|line| !line.is_empty()),
                    filter_text: Some(format!("[^{}", definition.label)),
                    text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                        range,
                        new_text: format!("[^{}]", definition.label),
                    })),
                    ..Default::default()
                })
                .collect(),
        )
    }

    pub fn resolve_completion(&self, completion: CompletionItem) -> CompletionItem {
        completion
    }

    pub fn handle_workspace_symbols(
        &self,
        params: WorkspaceSymbolParams,
    ) -> WorkspaceSymbolResponse {
        self.search_index
            .search(&params.query)
            .iter()
            .map(|p| p.path_to_symbol(&self.base_path))
            .filter(|p| !p.name.is_empty())
            .collect_vec()
            .to_response()
    }

    pub fn handle_goto_definition(&self, params: GotoDefinitionParams) -> DefinitionResult {
        let key = params
            .text_document_position_params
            .text_document
            .uri
            .to_key(&self.base_path);
        let relative_to = key.parent();
        let position = params.text_document_position_params.position;

        if let Some(label) = self.footnote_reference_label_at(&key, position.to_model()) {
            let uri = params.text_document_position_params.text_document.uri;
            return DefinitionResult::Internal(
                match self
                    .graph()
                    .parser(&key)
                    .and_then(|parser| parser.footnote_definition(&label))
                {
                    Some(definition) => GotoDefinitionResponse::Scalar(Location::new(
                        uri,
                        definition.label_range.to_lsp(),
                    )),
                    None => GotoDefinitionResponse::Array(vec![]),
                },
            );
        }

        let Some(url) = self
            .graph()
            .parser(&key)
            .and_then(|parser| parser.url_at(position.to_model()))
        else {
            return DefinitionResult::Internal(GotoDefinitionResponse::Array(vec![]));
        };

        if !is_ref_url(&url) {
            return DefinitionResult::External(url);
        }

        let location_url = match self.ref_type_at(&key, position.to_model()) {
            ReferenceType::Regular => {
                if key_escapes_workspace(Key::from_rel_document_link(&url, &relative_to).as_str()) {
                    return DefinitionResult::Internal(GotoDefinitionResponse::Array(vec![]));
                }
                self.base_path.resolve_relative_url(&url, &relative_to)
            }
            ReferenceType::WikiLink | ReferenceType::WikiLinkPiped => self
                .base_path
                .key_to_url(&self.graph.target_key(&Target::name(&url))),
        };

        DefinitionResult::Internal(GotoDefinitionResponse::Scalar(Location::new(
            location_url,
            Range::default(),
        )))
    }

    pub fn handle_document_formatting(&self, params: DocumentFormattingParams) -> Vec<TextEdit> {
        let key = params.text_document.uri.to_key(&self.base_path);

        if self.graph.maybe_key(&key).is_none() {
            return Vec::new();
        }

        let mut patch = self.graph.new_patch();
        patch
            .build_key(&key)
            .insert_from_iter((&self.graph).collect(&key).iter());

        vec![TextEdit {
            range: Range::new(Position::new(0, 0), Position::new(u32::MAX, 0)),
            new_text: patch.export_key(&key).unwrap(),
        }]
    }

    pub fn handle_inlay_hints(&self, params: InlayHintParams) -> Vec<InlayHint> {
        let key = params.text_document.uri.to_key(&self.base_path);

        self.container_hint(&key)
            .into_iter()
            .chain(self.refs_counter_hints(&key))
            .chain(self.inclusion_edge_hints(&key))
            .collect_vec()
    }

    pub fn inclusion_edge_hints(&self, key: &Key) -> Vec<InlayHint> {
        self.graph
            .get_inclusion_edges_in(key)
            .into_iter()
            .filter_map(|id| {
                self.graph
                    .node_line_range(id)
                    .map(|range| (id, range.start))
            })
            .flat_map(|(id, line)| {
                self.graph
                    .reference_target_key(id)
                    .map(|key| self.graph.get_inclusion_edges_to(&key))
                    .map(|refs| {
                        refs.into_iter()
                            .filter_map(|ref_id| {
                                let ref_key = (&self.graph).get_node_key(ref_id)?;
                                if ref_key.eq(key) {
                                    None
                                } else {
                                    Some((ref_id, ref_key))
                                }
                            })
                            .sorted_by_key(|(_, ref_key)| ref_key.clone())
                            .unique_by(|(_, ref_key)| ref_key.clone())
                            .flat_map(|(id, _)| (&self.graph).get_container_document_ref_text(id))
                            .map(|s| format!("↖{}", s))
                            .join(" ")
                    })
                    .filter(|text| !text.is_empty())
                    .map(|text| (text, line))
            })
            .map(|(text, line)| text.to_hint_at(line as u32))
            .collect_vec()
    }

    pub fn container_hint(&self, key: &Key) -> Vec<InlayHint> {
        self.graph
            .get_inclusion_edges_to(key)
            .iter()
            .flat_map(|id| (&self.graph).get_container_document_ref_text(*id))
            .sorted()
            .dedup()
            .map(|text| format!("↖{}", text).to_hint_at(0))
            .collect_vec()
    }

    pub fn refs_counter_hints(&self, key: &Key) -> Vec<InlayHint> {
        let inline_refs = query::reference_count(&self.graph, key);

        if inline_refs > 0 {
            vec![format!("‹{}›", inline_refs).to_hint_at(0)]
        } else {
            vec![]
        }
    }

    pub fn handle_inline_values(&self, _: InlineValueParams) -> Vec<InlineValue> {
        vec![]
    }

    pub fn handle_document_symbols(&self, params: DocumentSymbolParams) -> DocumentSymbolResponse {
        let uri = params.text_document.uri;
        let key = uri.to_key(&self.base_path);
        let symbols = self
            .graph
            .maybe_key(&key)
            .map(|pointer| self.section_symbols(&pointer.collect_tree()))
            .unwrap_or_default();

        if self.hierarchical_document_symbols {
            DocumentSymbolResponse::Nested(symbols)
        } else {
            let mut flat = Vec::new();
            flatten_document_symbols(&symbols, None, &uri, &mut flat);
            DocumentSymbolResponse::Flat(flat)
        }
    }

    fn section_symbols(&self, tree: &Tree) -> Vec<DocumentSymbol> {
        tree.children
            .iter()
            .filter(|child| child.is_section())
            .flat_map(|child| self.section_symbol(child))
            .collect_vec()
    }

    #[allow(deprecated)]
    fn section_symbol(&self, tree: &Tree) -> Vec<DocumentSymbol> {
        let children = self.section_symbols(tree);
        let name = match &tree.node {
            Node::Section(_, inlines) => inlines.iter().map(|i| i.plain_text()).join(""),
            _ => String::new(),
        };
        let Some(header) = self.graph.node_line_range(tree.id) else {
            return children;
        };
        if name.trim().is_empty() {
            return children;
        }
        let end = self.section_end_line(tree, header.end);
        vec![DocumentSymbol {
            name: name.trim().to_string(),
            detail: None,
            kind: SymbolKind::OBJECT,
            tags: None,
            deprecated: None,
            range: Range::new(
                Position::new(header.start as u32, 0),
                Position::new(end as u32, 0),
            ),
            selection_range: Range::new(
                Position::new(header.start as u32, 0),
                Position::new(header.end as u32, 0),
            ),
            children: Some(children),
        }]
    }

    pub fn handle_prepare_rename(
        &self,
        params: TextDocumentPositionParams,
    ) -> Option<PrepareRenameResponse> {
        let key = params.text_document.uri.to_key(&self.base_path);
        let position = params.position.to_model();
        if let Some(parser) = self.graph().parser(&key) {
            if let Some(reference) = parser.footnote_reference_at(position) {
                return Some(PrepareRenameResponse::RangeWithPlaceholder {
                    range: reference.label_range().to_lsp(),
                    placeholder: reference.label,
                });
            }
            if let Some(definition) = parser.footnote_definition_at(position) {
                return Some(PrepareRenameResponse::RangeWithPlaceholder {
                    range: definition.label_text_range().to_lsp(),
                    placeholder: definition.label,
                });
            }
        }
        self.graph()
            .parser(&params.text_document.uri.to_key(&self.base_path))
            .and_then(|parser| parser.link_at(params.position.to_model()))
            .and_then(|link| {
                link.key_range()
                    .map(|range| PrepareRenameResponse::RangeWithPlaceholder {
                        range: range.to_lsp(),
                        placeholder: link.url().unwrap_or("".to_string()),
                    })
            })
    }

    pub fn handle_rename(
        &self,
        params: RenameParams,
    ) -> Result<Option<WorkspaceEdit>, ResponseError> {
        let doc_key = params
            .text_document_position
            .text_document
            .uri
            .to_key(&self.base_path);
        let relative_to = &doc_key.parent();
        let position = params.text_document_position.position.to_model();

        if let Some(label) = self.footnote_label_at(&doc_key, position) {
            return self.rename_footnote(&doc_key, &params, &label);
        }

        let reference_type = self.ref_type_at(&doc_key, position);

        if params.new_name.trim().is_empty() {
            return Result::Err(ResponseError {
                code: 1,
                message: "The file name cannot be empty".to_string(),
                data: None,
            });
        }

        let link_url = self
            .graph()
            .parser(&doc_key)
            .and_then(|parser| parser.url_at(position));
        let new_key = match reference_type {
            ReferenceType::WikiLink | ReferenceType::WikiLinkPiped => {
                Key::from_rel_link_url(&params.new_name, "")
            }
            ReferenceType::Regular => Key::from_rel_link_url(&params.new_name, relative_to),
        };

        if key_escapes_workspace(new_key.as_str()) {
            return Result::Err(ResponseError {
                code: 1,
                message: format!(
                    "The file name {} would leave the workspace",
                    params.new_name
                ),
                data: None,
            });
        }

        if query::key_exists(&self.graph, &new_key) {
            return Result::Err(ResponseError {
                code: 1,
                message: format!("The file name {} is already taken", params.new_name),
                data: None,
            });
        }

        Result::Ok(
            link_url
                .map(|url| self.resolve_link_key(&url, relative_to, reference_type))
                .filter(|key| query::key_exists(&self.graph, key))
                .and_then(|key| rename(&self.graph, &key, &new_key).ok())
                .map(|changes| {
                    let document_changes = changes
                        .updates
                        .iter()
                        .map(|(affected_key, markdown)| {
                            self.base_path
                                .key_to_url(affected_key)
                                .to_override_file_op(&self.base_path, markdown.clone())
                        })
                        .chain(
                            changes
                                .removes
                                .iter()
                                .map(|key| key.to_full_url(&self.base_path).to_delete_file_op()),
                        )
                        .chain(changes.creates.iter().flat_map(|(new_key, markdown)| {
                            vec![
                                new_key.to_full_url(&self.base_path).to_create_file_op(),
                                new_key
                                    .to_full_url(&self.base_path)
                                    .to_override_new_file_op(&self.base_path, markdown.clone()),
                            ]
                        }))
                        .collect();

                    WorkspaceEdit {
                        changes: None,
                        document_changes: Some(DocumentChanges::Operations(document_changes)),
                        change_annotations: None,
                    }
                }),
        )
    }

    fn rename_footnote(
        &self,
        key: &Key,
        params: &RenameParams,
        label: &str,
    ) -> Result<Option<WorkspaceEdit>, ResponseError> {
        let new_label = params.new_name.as_str();
        let rejection = |message: String| ResponseError {
            code: 1,
            message,
            data: None,
        };
        if new_label.is_empty() {
            return Err(rejection("The footnote label cannot be empty".to_string()));
        }
        if new_label.contains(|c: char| c.is_whitespace() || c == ']' || c == '[') {
            return Err(rejection(format!(
                "The footnote label {} cannot contain whitespace or brackets",
                new_label
            )));
        }
        let Some(parser) = self.graph().parser(key) else {
            return Ok(None);
        };
        let taken = parser.footnote_definitions().iter().any(|definition| {
            footnote_labels_match(&definition.label, new_label)
                && !footnote_labels_match(&definition.label, label)
        });
        if taken {
            return Err(rejection(format!(
                "The footnote label {} is already taken",
                new_label
            )));
        }
        let edits = parser
            .footnote_definitions()
            .into_iter()
            .filter(|definition| footnote_labels_match(&definition.label, label))
            .map(|definition| definition.label_text_range())
            .chain(
                parser
                    .footnote_references(label)
                    .into_iter()
                    .map(|reference| reference.label_range()),
            )
            .sorted_by_key(|range| (range.start.line, range.start.character))
            .map(|range| TextEdit {
                range: range.to_lsp(),
                new_text: new_label.to_string(),
            })
            .collect_vec();
        Ok(Some(WorkspaceEdit {
            changes: Some(HashMap::from([(
                params.text_document_position.text_document.uri.clone(),
                edits,
            )])),
            document_changes: None,
            change_annotations: None,
        }))
    }

    fn footnote_references(
        &self,
        key: &Key,
        params: &ReferenceParams,
        label: &str,
    ) -> Vec<Location> {
        let uri = &params.text_document_position.text_document.uri;
        let Some(parser) = self.graph().parser(key) else {
            return vec![];
        };
        parser
            .footnote_definitions()
            .into_iter()
            .filter(|definition| footnote_labels_match(&definition.label, label))
            .filter(|_| params.context.include_declaration)
            .map(|definition| definition.label_range)
            .chain(
                parser
                    .footnote_references(label)
                    .into_iter()
                    .map(|reference| reference.inline_range),
            )
            .sorted_by_key(|range| (range.start.line, range.start.character))
            .map(|range| Location::new(uri.clone(), range.to_lsp()))
            .collect_vec()
    }

    pub fn handle_references(&self, params: ReferenceParams) -> Vec<Location> {
        let key = params
            .text_document_position
            .text_document
            .uri
            .to_key(&self.base_path);

        let relative_to = &key.parent();
        let position = params.text_document_position.position.to_model();

        if let Some(label) = self.footnote_label_at(&key, position) {
            return self.footnote_references(&key, &params, &label);
        }

        let reference_type = self.ref_type_at(&key, position);

        let key_under_cursor = self
            .graph()
            .parser(&key)
            .and_then(|parser| parser.url_at(position))
            .map(|url| self.resolve_link_key(&url, relative_to, reference_type))
            .unwrap_or(key.clone());

        self.graph
            .get_inclusion_edges_to(&key_under_cursor.clone())
            .iter()
            .chain(
                self.graph
                    .get_reference_edges_to(&key_under_cursor.clone())
                    .iter()
                    .filter(|_| params.context.include_declaration),
            )
            .map(|id| (id, (&self.graph).node(*id).node_key()))
            .dedup()
            .filter(|(_, backlink_key)| backlink_key.ne(&key))
            .map(|(id, key)| {
                Location::new(
                    key.to_full_url(&self.base_path),
                    Range::new(
                        Position::new(
                            self.graph
                                .node_line_range(*id)
                                .map(|f| f.start as u32)
                                .unwrap_or(0),
                            0,
                        ),
                        Position::new(
                            self.graph
                                .node_line_range(*id)
                                .map(|f| f.end as u32)
                                .unwrap_or(0),
                            0,
                        ),
                    ),
                )
            })
            .sorted_by(|a, b| a.uri.cmp(&b.uri))
            .collect_vec()
    }

    pub fn handle_code_action(&self, params: &CodeActionParams) -> CodeActionResponse {
        let base_path: &BasePath = &self.base_path;

        let (start_character, end_character) = if self.lsp_client == LspClient::Helix {
            if params.range.end.character - params.range.start.character == 1 {
                (params.range.start.character, params.range.start.character)
            } else {
                (params.range.start.character, params.range.end.character)
            }
        } else {
            (params.range.start.character, params.range.end.character)
        };

        let key = params.text_document.uri.to_key(base_path);
        let selection = actions::TextRange {
            start: actions::Position {
                line: params.range.start.line,
                character: start_character,
            },
            end: actions::Position {
                line: params.range.end.line,
                character: end_character,
            },
        };

        all_action_types(&self.configuration)
            .into_iter()
            .filter(|action_provider| params.only_includes(&action_provider.action_kind()))
            .flat_map(|action_type| action_type.action(key.clone(), selection.clone(), self))
            .map(|action| action.to_code_action())
            .collect_vec()
    }

    pub fn handle_code_action_resolve(&self, code_action: &CodeAction) -> CodeAction {
        let base_path: &BasePath = &self.base_path;

        let Some(data) = code_action.data.clone() else {
            return code_action.clone();
        };

        let Some(key) = data.get("key").and_then(|v| v.as_str()).map(Key::name) else {
            return code_action.clone();
        };

        let Some(range) = data.get("range") else {
            return code_action.clone();
        };

        let Some(start) = range.get("start") else {
            return code_action.clone();
        };

        let Some(end) = range.get("end") else {
            return code_action.clone();
        };

        let Some(selection) = (|| {
            Some(actions::TextRange {
                start: actions::Position {
                    line: start.get("line")?.as_u64()? as u32,
                    character: start.get("character")?.as_u64()? as u32,
                },
                end: actions::Position {
                    line: end.get("line")?.as_u64()? as u32,
                    character: end.get("character")?.as_u64()? as u32,
                },
            })
        })() else {
            return code_action.clone();
        };

        let all_types = all_action_types(&self.configuration);

        let Some(action_provider) = all_types.iter().find(|action_provider| {
            code_action
                .kind
                .as_ref()
                .map(|kind| action_provider.action_kind().eq(kind))
                .unwrap_or(false)
        }) else {
            return code_action.clone();
        };

        let Some(changes) = action_provider.changes(key, selection, self) else {
            return code_action.clone();
        };

        let lsp_changes = actions::into_lsp_changes(changes);

        let mut action = code_action.clone();
        action.edit = Some(WorkspaceEdit {
            document_changes: Some(DocumentChanges::Operations(
                lsp_changes
                    .iter()
                    .map(|change| change.to_document_change(base_path))
                    .collect_vec(),
            )),
            ..Default::default()
        });

        action
    }

    pub fn handle_folding_range(&self, params: FoldingRangeParams) -> Vec<FoldingRange> {
        let key = params.text_document.uri.to_key(&self.base_path);

        let Some(tree) = self.graph.maybe_key(&key).map(|p| p.collect_tree()) else {
            return vec![];
        };

        let mut ranges = Vec::new();
        self.collect_folding_ranges(&tree, &mut ranges, 0, 1);
        ranges
    }

    fn collect_folding_ranges(
        &self,
        tree: &Tree,
        ranges: &mut Vec<FoldingRange>,
        level: u8,
        item_depth: u8,
    ) {
        let (child_level, child_item_depth) = match &tree.node {
            Node::Section(step, _) => {
                let own_level = level.saturating_add(*step);
                (own_level, own_level.saturating_add(1))
            }
            Node::Item(_, _) => (0, item_depth.saturating_add(1)),
            Node::Quote() | Node::Footnote(_) | Node::BulletList() | Node::OrderedList(_) => {
                (0, item_depth)
            }
            _ => (level, item_depth),
        };
        if let Some(line_range) = self.graph.node_line_range(tree.id) {
            let (end_line, collapsed_text) = match &tree.node {
                Node::Section(_, inlines) | Node::Item(_, inlines) => {
                    let end = self.section_end_line(tree, line_range.end);
                    let prefix_level = if tree.is_section() {
                        child_level
                    } else {
                        item_depth
                    };
                    let header_prefix = "#".repeat(prefix_level as usize);
                    let text: String = inlines.iter().map(|i| i.plain_text()).collect();
                    (
                        Some((end - 1) as u32),
                        Some(format!("{} {}", header_prefix, text)),
                    )
                }
                Node::Raw(lang, _) if line_range.end > line_range.start + 1 => {
                    (Some((line_range.end - 1) as u32), lang.clone())
                }
                Node::Quote() if line_range.end > line_range.start + 1 => {
                    (Some((line_range.end - 1) as u32), None)
                }
                Node::Footnote(_) if line_range.end > line_range.start + 1 => {
                    (Some((line_range.end - 1) as u32), None)
                }
                Node::BulletList()
                    if tree.children.len() > 1 && line_range.end > line_range.start + 1 =>
                {
                    let end = self.section_end_line(tree, line_range.end);
                    let first_item_text = tree
                        .children
                        .first()
                        .map(|child| child.node.plain_text())
                        .filter(|s| !s.is_empty())
                        .map(|s| format!("- {}", s));
                    (Some((end - 1) as u32), first_item_text)
                }
                Node::OrderedList(_)
                    if tree.children.len() > 1 && line_range.end > line_range.start + 1 =>
                {
                    let end = self.section_end_line(tree, line_range.end);
                    let first_item_text = tree
                        .children
                        .first()
                        .map(|child| child.node.plain_text())
                        .filter(|s| !s.is_empty())
                        .map(|s| format!("1. {}", s));
                    (Some((end - 1) as u32), first_item_text)
                }
                Node::Table(_) if line_range.end > line_range.start + 1 => {
                    (Some((line_range.end - 1) as u32), None)
                }
                _ => (None, None),
            };

            if let Some(end_line) = end_line {
                ranges.push(FoldingRange {
                    start_line: line_range.start as u32,
                    start_character: None,
                    end_line,
                    end_character: None,
                    kind: Some(FoldingRangeKind::Region),
                    collapsed_text,
                });
            }
        }

        for child in &tree.children {
            self.collect_folding_ranges(child, ranges, child_level, child_item_depth);
        }
    }

    fn section_end_line(&self, tree: &Tree, default: usize) -> usize {
        self.max_end_line_recursive(tree).unwrap_or(default)
    }

    fn max_end_line_recursive(&self, tree: &Tree) -> Option<usize> {
        let own_end = self.graph.node_line_range(tree.id).map(|r| r.end);
        let children_max = tree
            .children
            .iter()
            .filter_map(|c| self.max_end_line_recursive(c))
            .max();
        match (own_end, children_max) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }
}

#[allow(deprecated)]
fn flatten_document_symbols(
    symbols: &[DocumentSymbol],
    container_name: Option<&str>,
    uri: &Uri,
    flat: &mut Vec<SymbolInformation>,
) {
    for symbol in symbols {
        flat.push(SymbolInformation {
            name: symbol.name.clone(),
            kind: symbol.kind,
            tags: None,
            deprecated: None,
            location: Location::new(uri.clone(), symbol.range),
            container_name: container_name.map(str::to_string),
        });
        flatten_document_symbols(
            symbol.children.as_deref().unwrap_or_default(),
            Some(&symbol.name),
            uri,
            flat,
        );
    }
}

impl ActionContext for &Server {
    fn key_of(&self, node_id: NodeId) -> Key {
        (&self.graph).node(node_id).node_key()
    }

    fn collect(&self, key: &Key) -> Tree {
        (&self.graph).collect(key)
    }

    fn squash(&self, key: &Key, depth: u8) -> Tree {
        (&self.graph).squash(key, depth)
    }

    fn random_key(&self, parent: &str) -> Key {
        (&self.graph).random_key(parent)
    }

    fn markdown_options(&self) -> &MarkdownOptions {
        &self.configuration.markdown
    }

    fn format_options(&self) -> FormatOptions {
        self.configuration.format_options()
    }

    fn get_command(&self, name: &str) -> Option<&Command> {
        self.configuration.commands.get(name)
    }

    fn graph(&self) -> &Graph {
        &self.graph
    }

    fn patch(&self) -> Graph {
        self.graph.new_patch()
    }

    fn key_exists(&self, key: &Key) -> bool {
        self.graph.keys().contains(key)
    }

    fn get_inclusion_edges_to(&self, key: &Key) -> Vec<NodeId> {
        self.graph.get_inclusion_edges_to(key)
    }

    fn get_reference_edges_to(&self, key: &Key) -> Vec<NodeId> {
        self.graph.get_reference_edges_to(key)
    }

    fn get_ref_text(&self, key: &Key) -> Option<String> {
        self.graph.get_key_title(key)
    }

    fn unique_ids(&self, parent: &str, number: usize) -> Vec<String> {
        (&self.graph).unique_ids(parent, number)
    }

    fn random_keys(&self, parent: &str, number: usize) -> Vec<Key> {
        (&self.graph).random_keys(parent, number)
    }

    fn get_node_id_at(&self, key: &Key, line: usize) -> Option<NodeId> {
        (&self.graph).get_node_id_at(key, line)
    }

    fn get_document_markdown(&self, key: &Key) -> Option<String> {
        self.graph.get_document(key)
    }

    fn get_link_key_at(&self, key: &Key, line: usize, character: usize) -> Option<Key> {
        let parser = self.graph().parser(key)?;
        let position = liwe::model::Position { line, character };
        let url = parser.url_at(position)?;

        if !is_ref_url(&url) {
            return None;
        }

        let reference_type = self.ref_type_at(key, position);
        let target_key = self.resolve_link_key(&url, &key.parent(), reference_type);
        self.graph.maybe_key(&target_key)?;
        Some(target_key)
    }

    fn get_link_text_at(&self, key: &Key, line: usize, character: usize) -> Option<String> {
        let parser = self.graph().parser(key)?;
        let position = liwe::model::Position { line, character };
        let link = parser.link_at(position)?;
        Some(link.to_plain_text())
    }

    fn now(&self) -> SystemTime {
        self.override_now.unwrap_or_else(SystemTime::now)
    }
}

#[cfg(test)]
mod fs_sync_tests {
    use super::*;
    use diwe::fs::new_from_hashmap;
    use std::collections::HashMap;
    use std::path::Path;
    use std::str::FromStr;
    use url::Url;

    fn server_at(base_path: &str, docs: &[(&str, &str)]) -> Server {
        let mut map = HashMap::new();
        for (key, content) in docs {
            map.insert(key.to_string(), content.to_string());
        }
        Server::new(ServerConfig {
            base_path: base_path.to_string(),
            state: new_from_hashmap(map),
            sequential_ids: Some(true),
            configuration: Configuration::default(),
            lsp_client: LspClient::Unknown,
            hierarchical_document_symbols: true,
            override_now: None,
        })
    }

    fn server_with(docs: &[(&str, &str)]) -> Server {
        let base_path = if cfg!(windows) { "C:/kb" } else { "/kb" };
        server_at(base_path, docs)
    }

    fn doc_uri(key: &str) -> Uri {
        let prefix = if cfg!(windows) {
            "file:///c:/kb/"
        } else {
            "file:///kb/"
        };
        Uri::from_str(&format!("{prefix}{key}.md")).unwrap()
    }

    fn outside_uri() -> Uri {
        let url = if cfg!(windows) {
            "file:///c:/elsewhere/x.md"
        } else {
            "file:///elsewhere/x.md"
        };
        Uri::from_str(url).unwrap()
    }

    fn workspace_with(docs: &[(&str, &str)]) -> (tempfile::TempDir, Server) {
        let dir = tempfile::tempdir().unwrap();
        for (key, content) in docs {
            std::fs::write(dir.path().join(format!("{key}.md")), content).unwrap();
        }
        let server = server_at(&dir.path().to_string_lossy(), docs);
        (dir, server)
    }

    fn dir_doc_uri(dir: &Path, key: &str) -> Uri {
        let url = Url::from_file_path(dir.join(format!("{key}.md"))).unwrap();
        Uri::from_str(url.as_str()).unwrap()
    }

    fn open_params(uri: Uri, text: &str) -> DidOpenTextDocumentParams {
        DidOpenTextDocumentParams {
            text_document: TextDocumentItem {
                uri,
                language_id: "markdown".to_string(),
                version: 1,
                text: text.to_string(),
            },
        }
    }

    fn close_params(uri: Uri) -> DidCloseTextDocumentParams {
        DidCloseTextDocumentParams {
            text_document: TextDocumentIdentifier { uri },
        }
    }

    fn change_params(uri: Uri, text: &str) -> DidChangeTextDocumentParams {
        DidChangeTextDocumentParams {
            text_document: VersionedTextDocumentIdentifier { uri, version: 2 },
            content_changes: vec![TextDocumentContentChangeEvent {
                range: None,
                range_length: None,
                text: text.to_string(),
            }],
        }
    }

    #[test]
    fn apply_external_update_replaces_in_memory_document() {
        let (dir, mut server) = workspace_with(&[("a", "# Doc A\n")]);
        std::fs::write(dir.path().join("a.md"), "# Renamed A\n").unwrap();

        server.apply_external_update("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Renamed A\n".to_string())
        );
    }

    #[test]
    fn apply_external_update_adds_new_document() {
        let (dir, mut server) = workspace_with(&[("a", "# Doc A\n")]);
        std::fs::write(dir.path().join("b.md"), "# Doc B\n").unwrap();

        server.apply_external_update("b".into());

        assert_eq!(
            server.graph.get_document(&"b".into()),
            Some("# Doc B\n".to_string())
        );
    }

    #[test]
    fn apply_external_removal_drops_in_memory_document() {
        let (dir, mut server) = workspace_with(&[("a", "# Doc A\n"), ("b", "# Doc B\n")]);
        std::fs::remove_file(dir.path().join("b.md")).unwrap();

        server.apply_external_removal("b".into());

        assert_eq!(server.graph.get_document(&"b".into()), None);
        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Doc A\n".to_string())
        );
    }

    fn server_with_documents(count: usize) -> Server {
        let mut map = HashMap::new();
        for index in 0..count {
            map.insert(
                format!("doc{index}"),
                format!("# Title {index}\n\nBody text for document {index}.\n"),
            );
        }
        let base_path = if cfg!(windows) { "C:/kb" } else { "/kb" };
        Server::new(ServerConfig {
            base_path: base_path.to_string(),
            state: new_from_hashmap(map),
            sequential_ids: Some(true),
            configuration: Configuration::default(),
            lsp_client: LspClient::Unknown,
            hierarchical_document_symbols: true,
            override_now: None,
        })
    }

    fn rebuilds_for_deleted_batch(count: usize) -> usize {
        let mut server = server_with_documents(count + 1);
        server.refresh_search_index();
        let baseline = server.search_index_rebuilds();

        server.handle_did_change_watched_files(DidChangeWatchedFilesParams {
            changes: (0..count)
                .map(|index| FileEvent {
                    uri: doc_uri(&format!("doc{index}")),
                    typ: FileChangeType::DELETED,
                })
                .collect(),
        });
        server.refresh_search_index();

        server.search_index_rebuilds() - baseline
    }

    #[test]
    fn a_batch_of_deletions_costs_one_rebuild_whatever_its_size() {
        assert_eq!(rebuilds_for_deleted_batch(1), 1);
        assert_eq!(rebuilds_for_deleted_batch(10), 1);
        assert_eq!(rebuilds_for_deleted_batch(200), 1);
    }

    #[test]
    fn many_external_changes_cost_one_rebuild() {
        let documents: Vec<(String, String)> = (0..200)
            .map(|index| (format!("doc{index}"), format!("# Title {index}\n")))
            .collect();
        let docs: Vec<(&str, &str)> = documents
            .iter()
            .map(|(key, content)| (key.as_str(), content.as_str()))
            .collect();
        let (dir, mut server) = workspace_with(&docs);
        server.refresh_search_index();
        let baseline = server.search_index_rebuilds();

        for index in 0..100 {
            std::fs::remove_file(dir.path().join(format!("doc{index}.md"))).unwrap();
            server.apply_external_removal(format!("doc{index}").into());
        }
        for index in 100..150 {
            std::fs::write(
                dir.path().join(format!("doc{index}.md")),
                format!("# Changed {index}\n"),
            )
            .unwrap();
            server.apply_external_update(format!("doc{index}").into());
        }

        assert_eq!(server.search_index_rebuilds(), baseline);

        server.refresh_search_index();

        assert_eq!(server.search_index_rebuilds(), baseline + 1);
        assert_eq!(server.graph.keys().len(), 100);
        assert_eq!(
            server.graph.get_document(&"doc100".into()),
            Some("# Changed 100\n".to_string())
        );
    }

    #[test]
    fn many_editor_edits_cost_one_rebuild_before_the_next_read() {
        let mut server = server_with_documents(3);
        server.refresh_search_index();
        let baseline = server.search_index_rebuilds();

        for edit in 0..100 {
            server.handle_did_change_text_document(change_params(
                doc_uri("doc0"),
                &format!("# Edit {edit}\n"),
            ));
        }

        assert_eq!(server.search_index_rebuilds(), baseline);

        server.refresh_search_index();

        assert_eq!(server.search_index_rebuilds(), baseline + 1);
    }

    #[test]
    fn startup_defers_the_first_index_build() {
        let server = server_with_documents(3);

        assert_eq!(server.search_index_rebuilds(), 0);
        assert!(server.search_index_is_dirty());
    }

    #[test]
    fn refreshing_a_clean_index_does_not_rebuild() {
        let mut server = server_with_documents(3);
        server.refresh_search_index();
        let baseline = server.search_index_rebuilds();

        for _ in 0..10 {
            server.refresh_search_index();
        }

        assert_eq!(server.search_index_rebuilds(), baseline);
    }

    #[test]
    fn changes_that_do_nothing_cost_no_rebuild() {
        let (_dir, mut server) = workspace_with(&[("a", "# Doc A\n")]);
        server.refresh_search_index();
        let baseline = server.search_index_rebuilds();

        server.apply_external_update("a".into());
        server.apply_external_removal("b".into());
        server.refresh_search_index();

        assert_eq!(server.search_index_rebuilds(), baseline);
    }

    #[test]
    fn changes_to_open_documents_cost_no_rebuild() {
        let mut server = server_with(&[("a", "# Doc A\n")]);
        server.handle_did_open_text_document(open_params(doc_uri("a"), "# Doc A\n"));
        server.refresh_search_index();
        let baseline = server.search_index_rebuilds();

        server.apply_external_update("a".into());
        server.apply_external_removal("a".into());
        server.refresh_search_index();

        assert_eq!(server.search_index_rebuilds(), baseline);
    }

    #[test]
    fn apply_external_removal_of_unknown_key_keeps_other_documents() {
        let mut server = server_with(&[("a", "# Doc A\n")]);

        server.apply_external_removal("b".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Doc A\n".to_string())
        );
    }

    #[test]
    fn apply_external_update_with_identical_content_keeps_document() {
        let (_dir, mut server) = workspace_with(&[("a", "# Doc A\n")]);

        server.apply_external_update("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Doc A\n".to_string())
        );
    }

    #[test]
    fn external_update_skipped_while_document_open() {
        let mut server = server_with(&[("a", "# Doc A\n")]);
        server.handle_did_open_text_document(open_params(doc_uri("a"), "# Doc A\n"));

        server.apply_external_update("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Doc A\n".to_string())
        );
    }

    #[test]
    fn external_removal_skipped_while_document_open() {
        let mut server = server_with(&[("a", "# Doc A\n")]);
        server.handle_did_open_text_document(open_params(doc_uri("a"), "# Doc A\n"));

        server.apply_external_removal("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Doc A\n".to_string())
        );
    }

    #[test]
    fn external_echo_does_not_revert_open_buffer() {
        let mut server = server_with(&[("a", "# Doc A\n")]);
        server.handle_did_open_text_document(open_params(doc_uri("a"), "# Doc A\n"));
        server.handle_did_change_text_document(change_params(doc_uri("a"), "# Doc A Newer\n"));

        server.apply_external_update("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Doc A Newer\n".to_string())
        );
    }

    #[test]
    fn did_open_replaces_content_with_buffer_text() {
        let mut server = server_with(&[("a", "# Doc A\n")]);

        server.handle_did_open_text_document(open_params(doc_uri("a"), "# Buffer A\n"));

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Buffer A\n".to_string())
        );
    }

    #[test]
    fn did_open_twice_keeps_document_owned_by_buffer() {
        let mut server = server_with(&[("a", "# Doc A\n")]);

        server.handle_did_open_text_document(open_params(doc_uri("a"), "# Doc A\n"));
        server.handle_did_open_text_document(open_params(doc_uri("a"), "# Doc A\n"));
        server.apply_external_update("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Doc A\n".to_string())
        );
    }

    #[test]
    fn did_open_outside_base_path_is_ignored() {
        let mut server = server_with(&[("a", "# Doc A\n")]);

        server.handle_did_open_text_document(open_params(outside_uri(), "# Phantom\n"));

        assert_eq!(server.graph.get_document(&Key::name("elsewhere/x")), None);
    }

    #[test]
    fn did_close_adopts_disk_content() {
        let dir = tempfile::tempdir().unwrap();
        let mut server = server_at(&dir.path().to_string_lossy(), &[("a", "# Doc A\n")]);
        let uri = dir_doc_uri(dir.path(), "a");
        server.handle_did_open_text_document(open_params(uri.clone(), "# Buffer A\n"));
        std::fs::write(dir.path().join("a.md"), "# Disk A\n").unwrap();

        server.handle_did_close_text_document(close_params(uri));

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Disk A\n".to_string())
        );
    }

    #[test]
    fn did_close_removes_document_when_file_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let mut server = server_at(&dir.path().to_string_lossy(), &[("a", "# Doc A\n")]);
        let uri = dir_doc_uri(dir.path(), "a");
        server.handle_did_open_text_document(open_params(uri.clone(), "# Buffer A\n"));

        server.handle_did_close_text_document(close_params(uri));

        assert_eq!(server.graph.get_document(&"a".into()), None);
    }

    #[test]
    fn did_close_releases_ownership_for_external_updates() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.md"), "# Doc A\n").unwrap();
        let mut server = server_at(&dir.path().to_string_lossy(), &[("a", "# Doc A\n")]);
        let uri = dir_doc_uri(dir.path(), "a");
        server.handle_did_open_text_document(open_params(uri.clone(), "# Doc A\n"));
        server.handle_did_close_text_document(close_params(uri));
        std::fs::write(dir.path().join("a.md"), "# External A\n").unwrap();

        server.apply_external_update("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# External A\n".to_string())
        );
    }

    #[test]
    fn did_close_without_open_removes_document_missing_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let mut server = server_at(&dir.path().to_string_lossy(), &[("a", "# Doc A\n")]);

        server.handle_did_close_text_document(close_params(dir_doc_uri(dir.path(), "a")));

        assert_eq!(server.graph.get_document(&"a".into()), None);
    }

    #[test]
    fn client_deletion_of_an_existing_file_keeps_the_document() {
        let (dir, mut server) = workspace_with(&[("a", "# Doc A\n")]);
        std::fs::write(dir.path().join("a.md"), "# Recreated A\n").unwrap();

        server.handle_did_change_watched_files(DidChangeWatchedFilesParams {
            changes: vec![FileEvent {
                uri: dir_doc_uri(dir.path(), "a"),
                typ: FileChangeType::DELETED,
            }],
        });

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Recreated A\n".to_string())
        );
    }

    #[test]
    fn a_stale_external_update_takes_the_newer_contents_from_disk() {
        let (dir, mut server) = workspace_with(&[("a", "# Doc A\n")]);
        std::fs::write(dir.path().join("a.md"), "# Newer A\n").unwrap();

        server.apply_external_update("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Newer A\n".to_string())
        );
    }

    #[test]
    fn an_external_removal_of_a_recreated_file_keeps_the_document() {
        let (dir, mut server) = workspace_with(&[("a", "# Doc A\n")]);
        std::fs::write(dir.path().join("a.md"), "# Recreated A\n").unwrap();

        server.apply_external_removal("a".into());

        assert_eq!(
            server.graph.get_document(&"a".into()),
            Some("# Recreated A\n".to_string())
        );
    }
}
