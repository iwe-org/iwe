pub mod watcher;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;

use chrono::Local;
use diwe::config::{
    ActionDefinition, CompletionOptions, Configuration, DEFAULT_KEY_DATE_FORMAT, MarkdownOptions,
    NoteTemplate, schemas_dir_in, workspace_path_in,
};
use diwe::find::{DocumentFinder, FindOptions, FindOutput};
use diwe::fs::{
    key_escapes_workspace, new_for_path, new_from_hashmap, path_crosses_symlink,
    workspace_document_path,
};
use diwe::require_documents;
use diwe::retrieve::{DocumentReader, RetrieveOptions, RetrieveOutput};
use diwe::schema::{
    KeyReport, pending_from_changes, render_reports_text, validate_pending_documents,
    validate_pending_documents_in,
};
use diwe::search::Bm25Index;
use diwe::search_query::{build_index, corpus_text};
use diwe::stats::{
    Finding, GraphStatistics, KeyStatistics, KeyStatisticsReport, SimilarityIndex,
    mutation_findings,
};
use diwe::tokens::Truncation;
use liwe::collation::TitleCollator;
use liwe::graph::{Graph, GraphContext};
use liwe::locale::get_locale;
use liwe::model::tree::{Tree, TreeIter};
use liwe::model::{Key, strip_doc_extension};
use liwe::operations::{
    AttachTarget, Changes, ExtractConfig, InlineConfig, OperationError, SelectError,
    attach_reference, delete as op_delete, delete_all, extract as op_extract, extract_to_key,
    inline as op_inline, references, rename as op_rename, sections, select_reference,
    select_section,
};
use liwe::query::cli::parse_projection;
use liwe::query::{
    self, Filter, InclusionAnchor, Operation, OperationKind, Outcome, ProjectionBase, execute,
    parse_operation, strict_guard_violations,
};
use minijinja::{Environment, context};
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::*;
use rmcp::schemars::JsonSchema;
use rmcp::service::RequestContext;
use rmcp::{ErrorData as McpError, ServerHandler, tool_handler};
use rmcp::{RoleServer, prompt, prompt_handler, prompt_router, tool, tool_router};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, RwLock};
use watcher::reload_document_from_disk;

fn to_json_result<T: Serialize>(output: &T) -> Result<CallToolResult, McpError> {
    let json =
        serde_json::to_string(output).map_err(|e| McpError::internal_error(e.to_string(), None))?;
    Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
}

#[derive(Serialize)]
struct TruncationNote<'a> {
    truncated: bool,
    emitted: usize,
    matched: usize,
    clipped: &'a [String],
    tokens: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    budget: Option<usize>,
    hint: &'static str,
}

fn to_json_result_with_truncation<T: Serialize>(
    output: &T,
    truncation: &Truncation,
) -> Result<CallToolResult, McpError> {
    let json =
        serde_json::to_string(output).map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let mut blocks = vec![ContentBlock::text(json)];
    if truncation.is_truncated() {
        blocks.push(ContentBlock::text(truncation_note(truncation)));
    }
    Ok(CallToolResult::success(blocks))
}

fn truncation_note(truncation: &Truncation) -> String {
    let note = TruncationNote {
        truncated: true,
        emitted: truncation.emitted,
        matched: truncation.matched,
        clipped: &truncation.clipped,
        tokens: truncation.tokens,
        budget: truncation.budget,
        hint: "Output was bounded. To see more, narrow the query, raise max_tokens/limit/max_document_tokens, or re-run excluding the returned keys.",
    };
    serde_json::to_string(&note).unwrap_or_else(|_| "{\"truncated\":true}".to_string())
}

fn to_json_result_with_warnings<T: Serialize>(
    output: &T,
    warnings: &[String],
) -> Result<CallToolResult, McpError> {
    let json =
        serde_json::to_string(output).map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let mut blocks = vec![ContentBlock::text(json)];
    for warning in warnings {
        blocks.push(ContentBlock::text(format!("warning: {}", warning)));
    }
    Ok(CallToolResult::success(blocks))
}

fn to_text_result(text: String) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
}

#[derive(Serialize)]
struct CreateResult {
    key: String,
    created: bool,
}

fn schema_violation_error(reports: &[KeyReport]) -> McpError {
    let mut message = String::from("schema validation failed; change rejected:\n");
    message.push_str(&render_reports_text(reports));
    McpError::invalid_params(message, Some(serde_json::json!({ "violations": reports })))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum KeyDepthParam {
    Bare(String),
    Qualified { key: String, depth: Option<u8> },
}

impl KeyDepthParam {
    fn anchor(&self, default_depth: Option<u8>) -> InclusionAnchor {
        let (key, depth) = match self {
            KeyDepthParam::Bare(s) => (s.clone(), None),
            KeyDepthParam::Qualified { key, depth } => (key.clone(), *depth),
        };
        let raw = depth.or(default_depth);
        let max = match raw {
            None => u32::MAX,
            Some(0) => u32::MAX,
            Some(n) => u32::from(n),
        };
        InclusionAnchor::with_max(key, max)
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct SelectorParams {
    #[schemars(
        description = "Restrict to candidates that are sub-documents of EVERY listed key (AND). Each entry is either a bare KEY or {key, depth}."
    )]
    #[serde(rename = "in", default)]
    pub in_: Vec<KeyDepthParam>,
    #[schemars(
        description = "Restrict to candidates that are sub-documents of AT LEAST ONE listed key (OR)."
    )]
    #[serde(default)]
    pub in_any: Vec<KeyDepthParam>,
    #[schemars(description = "Exclude candidates that are sub-documents of ANY listed key (NOT).")]
    #[serde(default)]
    pub not_in: Vec<KeyDepthParam>,
    #[schemars(
        description = "Default depth for in / in_any / not_in entries that don't specify their own depth. Omit for unbounded."
    )]
    #[serde(default)]
    pub max_depth: Option<u8>,
}

impl SelectorParams {
    pub fn is_empty(&self) -> bool {
        self.in_.is_empty()
            && self.in_any.is_empty()
            && self.not_in.is_empty()
            && self.max_depth.is_none()
    }

    pub fn to_filter(&self) -> Option<Filter> {
        if self.is_empty() {
            return None;
        }
        let mut conjuncts: Vec<Filter> = Vec::new();
        for kd in &self.in_ {
            conjuncts.push(Filter::IncludedBy(Box::new(kd.anchor(self.max_depth))));
        }
        if !self.in_any.is_empty() {
            conjuncts.push(Filter::Or(
                self.in_any
                    .iter()
                    .map(|kd| Filter::IncludedBy(Box::new(kd.anchor(self.max_depth))))
                    .collect(),
            ));
        }
        for kd in &self.not_in {
            conjuncts.push(Filter::Nor(vec![Filter::IncludedBy(Box::new(
                kd.anchor(self.max_depth),
            ))]));
        }
        Some(Filter::And(conjuncts))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindParams {
    #[schemars(description = "Fuzzy match on document title and key")]
    pub fuzzy: Option<String>,
    #[schemars(description = "Lexical (BM25) full-text match on title and body")]
    pub lexical: Option<String>,
    #[schemars(description = "Only return documents that reference this key")]
    pub refs_to: Option<String>,
    #[schemars(description = "Only return documents referenced by this key")]
    pub refs_from: Option<String>,
    #[schemars(
        description = "Maximum number of results to return. Unlimited if omitted (0 also = unlimited)."
    )]
    pub limit: Option<usize>,
    #[schemars(
        description = "Cap total projected `$content` tokens across all results. Unlimited if omitted (0 also = unlimited)."
    )]
    pub max_tokens: Option<usize>,
    #[schemars(
        description = "Cap projected `$content` tokens per result. Unlimited if omitted (0 also = unlimited)."
    )]
    pub max_document_tokens: Option<usize>,
    #[schemars(
        description = "Replacement projection (e.g. '$title,priority' or 'body=$content,parents=$includedBy'). Bare names are frontmatter fields, and project null when the document has no such field; document fields are `$`-selectors (`$key`, `$title`, `$content`, `$includedBy`, ...). Mutually exclusive with add_fields."
    )]
    pub project: Option<String>,
    #[schemars(
        description = "Additive projection: same grammar as project (bare names are frontmatter fields, `$`-selectors are the document's own), extends defaults rather than replacing. Mutually exclusive with project."
    )]
    pub add_fields: Option<String>,
    #[serde(flatten)]
    pub selector: SelectorParams,
}

impl TryFrom<FindParams> for FindOptions {
    type Error = McpError;

    fn try_from(p: FindParams) -> Result<Self, Self::Error> {
        let project = match (p.project.as_deref(), p.add_fields.as_deref()) {
            (Some(_), Some(_)) => {
                return Err(McpError::invalid_params(
                    "project and add_fields are mutually exclusive".to_string(),
                    None,
                ));
            }
            (Some(s), None) => Some(
                parse_projection(s, ProjectionBase::Empty)
                    .map_err(|e| McpError::invalid_params(e, None))?,
            ),
            (None, Some(s)) => Some(
                parse_projection(s, ProjectionBase::Document)
                    .map_err(|e| McpError::invalid_params(e, None))?,
            ),
            (None, None) => None,
        };
        Ok(FindOptions {
            fuzzy: p.fuzzy,
            lexical: p.lexical,
            refs_to: p.refs_to.map(|k| Key::from_stripped(&k)),
            refs_from: p.refs_from.map(|k| Key::from_stripped(&k)),
            filter: p.selector.to_filter(),
            limit: p.limit,
            sort: None,
            project,
            max_tokens: p.max_tokens,
            max_document_tokens: p.max_document_tokens,
        })
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct ExpandParams {
    #[schemars(description = "Levels of inclusion descendants to pull in (0 = unbounded).")]
    pub includes: Option<u64>,
    #[schemars(description = "Levels of inclusion ancestors to pull in (0 = unbounded).")]
    #[serde(rename = "includedBy")]
    pub included_by: Option<u64>,
    #[schemars(description = "Hops of outbound reference links to follow (0 = unbounded).")]
    pub references: Option<u64>,
    #[schemars(description = "Hops of inbound reference links to follow (0 = unbounded).")]
    #[serde(rename = "referencedBy")]
    pub referenced_by: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RetrieveParams {
    #[schemars(
        description = "Document keys to retrieve, or the candidate set searched within when `search`/`fuzzy` is present. Unknown keys are an error unless searching, where they match nothing. Can be empty when a structural selector is provided."
    )]
    #[serde(default)]
    pub keys: Vec<String>,
    #[schemars(
        description = "Seed search: BM25 full-text query over title and body. Present → the tool searches the candidate set and reads the ordered seeds."
    )]
    pub search: Option<String>,
    #[schemars(
        description = "Seed search: fuzzy query over title and key. Fuses with `search` (RRF)."
    )]
    pub fuzzy: Option<String>,
    #[schemars(
        description = "Expansion directions to follow out from each seed: object over includes / includedBy / references / referencedBy → integer depths (0 = unbounded, omitted = not followed). Expansion is doc-only when omitted."
    )]
    pub expand: Option<ExpandParams>,
    #[schemars(description = "DEPRECATED: use `expand: { includes: N }`.")]
    pub depth: Option<u8>,
    #[schemars(description = "DEPRECATED: use `expand: { includedBy: N }`.")]
    pub context: Option<u8>,
    #[schemars(description = "DEPRECATED: use `expand: { references: 1 }`.")]
    pub links: Option<bool>,
    #[schemars(description = "Include incoming inline references. Default: true")]
    pub backlinks: Option<bool>,
    #[schemars(description = "Document keys to exclude from results")]
    pub exclude: Option<Vec<String>>,
    #[schemars(
        description = "Populate the `includes` array with child document edges. Default: false"
    )]
    pub children: Option<bool>,
    #[schemars(
        description = "Include each document's frontmatter as a `frontmatter` object, omitted when the document has none. Default: true"
    )]
    pub frontmatter: Option<bool>,
    #[schemars(
        description = "Cap the number of seed documents kept before expansion — top-N by relevance when searching, the first N of the selection otherwise. Unlimited if omitted (0 also = unlimited)."
    )]
    pub limit: Option<usize>,
    #[schemars(
        description = "Cap the number of documents returned after expansion, trimming periphery documents first. Unlimited if omitted (0 also = unlimited)."
    )]
    pub max_documents: Option<usize>,
    #[schemars(
        description = "Cap total content tokens across all documents. Unlimited if omitted (0 also = unlimited)."
    )]
    pub max_tokens: Option<usize>,
    #[schemars(
        description = "Cap content tokens per document. Unlimited if omitted (0 also = unlimited)."
    )]
    pub max_document_tokens: Option<usize>,
    #[serde(flatten)]
    pub selector: SelectorParams,
}

impl RetrieveParams {
    fn searching(&self) -> bool {
        self.search.is_some() || self.fuzzy.is_some()
    }

    fn validate_expand(&self) -> Result<(), String> {
        if self.expand.is_some()
            && (self.depth.is_some() || self.context.is_some() || self.links.unwrap_or(false))
        {
            return Err(
                "`expand` cannot be combined with the deprecated `depth` / `context` / `links` aliases"
                    .to_string(),
            );
        }
        Ok(())
    }

    fn expansion(&self) -> (u32, u32, u32, u32) {
        use diwe::retrieve::expand_depth;
        if let Some(e) = &self.expand {
            return (
                e.includes.map(expand_depth).unwrap_or(0),
                e.included_by.map(expand_depth).unwrap_or(0),
                e.references.map(expand_depth).unwrap_or(0),
                e.referenced_by.map(expand_depth).unwrap_or(0),
            );
        }
        (
            self.depth.map(u32::from).unwrap_or(0),
            self.context.map(u32::from).unwrap_or(0),
            if self.links.unwrap_or(false) { 1 } else { 0 },
            0,
        )
    }

    fn base_options(&self, graph: &Graph) -> RetrieveOptions {
        let (includes, included_by, references, referenced_by) = self.expansion();
        RetrieveOptions {
            includes,
            included_by,
            references,
            referenced_by,
            backlinks: self.backlinks.unwrap_or(true),
            exclude: self
                .exclude
                .clone()
                .unwrap_or_default()
                .into_iter()
                .map(|k| graph.resolve_existing_key(&k))
                .collect::<HashSet<_>>(),
            children: self.children.unwrap_or(false),
            frontmatter: self.frontmatter.unwrap_or(true),
            filter: None,
            limit: self.limit,
            max_documents: self.max_documents,
            max_tokens: self.max_tokens,
            max_document_tokens: self.max_document_tokens,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TreeParams {
    #[schemars(
        description = "Starting document keys. Unknown keys are an error. If empty and no selector, shows all root documents."
    )]
    pub keys: Option<Vec<String>>,
    #[schemars(description = "Maximum traversal depth. Default: 4")]
    pub depth: Option<u8>,
    #[serde(flatten)]
    pub selector: SelectorParams,
}

#[derive(Debug, Serialize)]
struct TreeNode {
    key: String,
    title: String,
    children: Vec<TreeNode>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct StatsParams {
    #[schemars(
        description = "Document key for per-document stats. Omit for aggregate graph statistics"
    )]
    pub key: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SquashParams {
    #[schemars(description = "Root document key to expand")]
    pub key: String,
    #[schemars(description = "Levels of references to expand. Default: 2")]
    pub depth: Option<u8>,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CreateIfExists {
    Fail,
    Skip,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateParams {
    #[schemars(
        required,
        description = "Document key — the created document's stable identity. Derive it from stable metadata (entity name, session date), not the title wording. Subdirectory keys allowed (e.g. people/ada); do not include a file extension."
    )]
    pub key: Option<String>,
    #[schemars(
        required,
        description = "The complete document, written verbatim: the YAML frontmatter block first (when there is one), then the markdown, normally starting with a `# Title` heading. Nothing is added or moved."
    )]
    pub content: Option<String>,
    #[schemars(
        description = "Behavior when the key already exists: \"fail\" (default) reports an error, \"skip\" leaves the existing document untouched and returns created: false, which makes retries idempotent."
    )]
    pub if_exists: Option<CreateIfExists>,
    #[schemars(skip)]
    pub template: Option<String>,
    #[schemars(skip)]
    pub variables: Option<serde_json::Map<String, serde_json::Value>>,
    #[schemars(skip)]
    pub frontmatter: Option<serde_json::Map<String, serde_json::Value>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpdateParams {
    #[schemars(description = "Document key to update")]
    pub key: String,
    #[schemars(description = "New full markdown content")]
    pub content: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DeleteParams {
    #[schemars(description = "Document key to delete")]
    pub key: String,
    #[schemars(description = "Preview changes without applying. Default: false")]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum QueryKind {
    Find,
    Count,
    Update,
    Delete,
}

impl From<QueryKind> for OperationKind {
    fn from(kind: QueryKind) -> Self {
        match kind {
            QueryKind::Find => OperationKind::Find,
            QueryKind::Count => OperationKind::Count,
            QueryKind::Update => OperationKind::Update,
            QueryKind::Delete => OperationKind::Delete,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct QueryParams {
    #[schemars(
        description = "Operation kind: find (read documents), count (count documents), update (mutate frontmatter and/or blocks), or delete (remove documents)."
    )]
    pub operation: QueryKind,
    #[schemars(
        description = "The operation document as YAML. Uses the IWE query + block-selection language: `filter` (with $content block membership), `project`/`addFields` ($content narrowing, $blocks, $matches), `sort` (`field: 1 | -1`, or `field: { order, collation }` with `binary` or a locale tag), `limit` for reads; `filter` + `update` (with block operators $replace, $replaceText, $insertBefore, $insertAfter, $append, $delete) for update; `filter` + `expect` for delete. This surface is always strict: every mutating application must carry an `expect` guard (document-level `expect`, and one per block operator)."
    )]
    pub document: String,
    #[schemars(
        description = "Preview mutations without writing to disk (update/delete only). Default: false."
    )]
    #[serde(default)]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Serialize)]
struct QueryUpdateOutput {
    dry_run: bool,
    changed: Vec<ChangeEntry>,
}

#[derive(Debug, Serialize)]
struct QueryCountOutput {
    count: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenameParams {
    #[schemars(description = "Current document key")]
    pub old_key: String,
    #[schemars(description = "New document key")]
    pub new_key: String,
    #[schemars(description = "Preview changes without applying. Default: false")]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Serialize)]
struct ChangesOutput {
    creates: Vec<ChangeEntry>,
    updates: Vec<ChangeEntry>,
    removes: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ChangeEntry {
    key: String,
    content: String,
}

impl From<&Changes> for ChangesOutput {
    fn from(c: &Changes) -> Self {
        ChangesOutput {
            creates: c
                .creates
                .iter()
                .map(|(k, v)| ChangeEntry {
                    key: k.to_string(),
                    content: v.clone(),
                })
                .collect(),
            updates: c
                .updates
                .iter()
                .map(|(k, v)| ChangeEntry {
                    key: k.to_string(),
                    content: v.clone(),
                })
                .collect(),
            removes: c.removes.iter().map(|k| k.to_string()).collect(),
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExtractParams {
    #[schemars(description = "Source document key")]
    pub key: String,
    #[schemars(description = "Section title to extract (case-insensitive partial match)")]
    pub section: Option<String>,
    #[schemars(description = "Block number to extract (1-indexed, use list mode to discover)")]
    pub block: Option<usize>,
    #[schemars(
        description = "List all sections with block numbers instead of extracting. Default: false"
    )]
    pub list: Option<bool>,
    #[schemars(
        description = "Key for the extracted document, bypassing the action's key_template. Fails if the document already exists"
    )]
    pub new_key: Option<String>,
    #[schemars(
        description = "Configured extract action whose key_template and link_type to use. Default: built-in slug template with markdown links"
    )]
    pub action: Option<String>,
    #[schemars(description = "Preview changes without applying. Default: false")]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct InlineParams {
    #[schemars(description = "Document key containing the block reference")]
    pub key: String,
    #[schemars(description = "Reference key or title to inline (partial match)")]
    pub reference: Option<String>,
    #[schemars(description = "Block number to inline (1-indexed, use list mode to discover)")]
    pub block: Option<usize>,
    #[schemars(description = "List all block references instead of inlining. Default: false")]
    pub list: Option<bool>,
    #[schemars(description = "Inline as blockquote instead of section. Default: false")]
    pub as_quote: Option<bool>,
    #[schemars(description = "Keep the target document after inlining. Default: false")]
    pub keep_target: Option<bool>,
    #[schemars(description = "Preview changes without applying. Default: false")]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Serialize)]
struct SectionEntry {
    block_number: usize,
    title: String,
}

#[derive(Debug, Serialize)]
struct ReferenceEntry {
    block_number: usize,
    key: String,
    title: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AttachParams {
    #[schemars(
        description = "Configured attach action(s) to attach to (e.g. 'today'). Pass one or more action names; the source is attached under each resolved target."
    )]
    #[serde(default)]
    pub to: Vec<String>,
    #[schemars(description = "Document key to attach as a block reference in the target(s)")]
    pub key: Option<String>,
    #[schemars(description = "List available attach actions instead of executing. Default: false")]
    pub list: Option<bool>,
    #[schemars(description = "Preview changes without applying. Default: false")]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Serialize)]
struct AttachActionEntry {
    name: String,
    title: String,
    target_key: String,
}

#[derive(Debug, Serialize)]
struct ConfigResource {
    markdown: MarkdownOptions,
    workspace: WorkspaceResourceView,
    library: WorkspaceResourceView,
    completion: CompletionOptions,
    templates: HashMap<String, NoteTemplate>,
    actions: Vec<ActionResourceView>,
}

#[derive(Debug, Clone, Serialize)]
struct WorkspaceResourceView {
    date_format: Option<String>,
    default_template: Option<String>,
    frontmatter_document_title: Option<String>,
    locale: Option<String>,
}

#[derive(Debug, Serialize)]
struct ActionResourceView {
    name: String,
    action_type: String,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_key: Option<String>,
}

impl ConfigResource {
    fn from_config(config: &Configuration, server: &IweServer) -> Result<Self, String> {
        let actions = config
            .actions
            .iter()
            .map(|(name, action)| {
                let (action_type, title, target_key) = match action {
                    ActionDefinition::Transform(a) => ("transform", a.title.clone(), None),
                    ActionDefinition::Attach(a) => (
                        "attach",
                        a.title.clone(),
                        Some(server.render_key_template(&a.key_template)?),
                    ),
                    ActionDefinition::Sort(a) => ("sort", a.title.clone(), None),
                    ActionDefinition::Inline(a) => ("inline", a.title.clone(), None),
                    ActionDefinition::Extract(a) => ("extract", a.title.clone(), None),
                    ActionDefinition::ExtractAll(a) => ("extract_all", a.title.clone(), None),
                    ActionDefinition::Link(a) => ("link", a.title.clone(), None),
                };
                Ok(ActionResourceView {
                    name: name.clone(),
                    action_type: action_type.to_string(),
                    title,
                    target_key,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;

        let workspace = WorkspaceResourceView {
            date_format: config.workspace.date_format.clone(),
            default_template: config.workspace.default_template.clone(),
            frontmatter_document_title: config.workspace.frontmatter_document_title.clone(),
            locale: config.workspace.locale.clone(),
        };

        Ok(Self {
            markdown: config.markdown.clone(),
            library: workspace.clone(),
            workspace,
            completion: config.completion.clone(),
            templates: config.templates.clone(),
            actions,
        })
    }
}

fn op_error_to_mcp(e: OperationError) -> McpError {
    McpError::invalid_params(e.to_string(), None)
}

fn escaping_key_error(key: &str) -> McpError {
    McpError::invalid_params(
        format!("Key '{key}' must stay inside the workspace: no leading '/' and no '..' segments"),
        None,
    )
}

fn write_error_to_mcp(e: std::io::Error) -> McpError {
    McpError::internal_error(format!("Failed to write to the workspace: {e}"), None)
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReviewPromptArgs {
    #[schemars(description = "Document key to review")]
    pub key: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RefactorPromptArgs {
    #[schemars(description = "Root document key to analyze for restructuring")]
    pub key: String,
}

const DEFAULT_INSTRUCTIONS: &str = "IWE knowledge graph server. Tools: iwe_find, iwe_retrieve, iwe_tree, iwe_stats, iwe_squash, iwe_create, iwe_update, iwe_delete, iwe_query, iwe_rename, iwe_extract, iwe_inline, iwe_normalize, iwe_attach. Prompts: explore, review, refactor. Resources: iwe://documents/{key}, iwe://tree, iwe://stats, iwe://config.";

fn server_instructions(custom: Option<&str>) -> String {
    match custom.map(str::trim).filter(|text| !text.is_empty()) {
        Some(text) => format!("{}\n\n{}", text, DEFAULT_INSTRUCTIONS),
        None => DEFAULT_INSTRUCTIONS.to_string(),
    }
}

#[derive(Clone)]
pub struct IweServer {
    graph: Arc<RwLock<Graph>>,
    base_path: Option<PathBuf>,
    project_path: Option<PathBuf>,
    config: Configuration,
    index: Arc<Mutex<Option<Bm25Index>>>,
    seen: Arc<Mutex<HashSet<Finding>>>,
    instructions: Option<String>,
}

#[tool_router]
impl IweServer {
    #[tool(
        description = "Search and discover documents in the knowledge graph. There is no query argument: pass the search text as `fuzzy` to match titles and keys, or as `lexical` to match words in titles and bodies. Supports fuzzy match on title and key (`fuzzy`), full-text match on title and body (`lexical`, fused with `fuzzy` when both are given), direct-reference filters (`refs_to`, `refs_from`), the structural set selector (`in` / `in_any` / `not_in` / `max_depth`) for transitive sub-document AND/OR/NOT queries with configurable depth, result and token caps (`limit`, `max_tokens`, `max_document_tokens`), and projections (`project`, `add_fields`)."
    )]
    async fn iwe_find(
        &self,
        Parameters(params): Parameters<FindParams>,
    ) -> Result<CallToolResult, McpError> {
        let options: FindOptions = params.try_into()?;
        let graph = self.graph.read().await;
        let index = (options.lexical.is_some() || options.fuzzy.is_some())
            .then(|| diwe::search_query::build_index(&graph, self.config.search_language()));
        let finder = match &index {
            Some(index) => DocumentFinder::with_index(&graph, index),
            None => DocumentFinder::new(&graph),
        };
        let output: FindOutput = finder.find(&options);
        to_json_result_with_truncation(&output.results, &output.truncation)
    }

    #[tool(
        description = "Retrieve documents from the knowledge graph. Reads the given `keys` (or search seeds) and expands the graph around them via `expand` (includes / includedBy / references / referencedBy). With `search`/`fuzzy`, seeds are found by relevance within the candidate set (keys + selector); `limit` caps the seeds before expansion and `max_documents` caps the documents returned after expansion."
    )]
    async fn iwe_retrieve(
        &self,
        Parameters(params): Parameters<RetrieveParams>,
    ) -> Result<CallToolResult, McpError> {
        params
            .validate_expand()
            .map_err(|e| McpError::invalid_params(e, None))?;
        let graph = self.graph.read().await;
        let reader = DocumentReader::new(&graph);
        let mut options = params.base_options(&graph);

        let output: RetrieveOutput = if params.searching() {
            let key_filter = (!params.keys.is_empty()).then(|| {
                Filter::Key(query::KeyOp::In(
                    params
                        .keys
                        .iter()
                        .map(|k| graph.resolve_existing_key(k))
                        .collect(),
                ))
            });
            let selector_filter = params.selector.to_filter();
            let candidate_filter = match (selector_filter, key_filter) {
                (Some(a), Some(b)) => Some(Filter::And(vec![a, b])),
                (Some(f), None) | (None, Some(f)) => Some(f),
                (None, None) => None,
            };
            let candidates: Vec<Key> = match &candidate_filter {
                None => graph.keys(),
                Some(f) => query::evaluate(f, &graph),
            };
            let spec = query::SearchSpec::new(params.search.clone(), params.fuzzy.clone());
            let index = diwe::search_query::build_index(&graph, self.config.search_language());
            let seeds = diwe::search_query::ranked(&graph, &index, &candidates, &spec);
            reader.retrieve_many(&seeds, &options)
        } else {
            let keys: Vec<Key> = params
                .keys
                .iter()
                .map(|k| graph.resolve_existing_key(k))
                .collect();
            require_documents(&graph, &keys).map_err(|e| McpError::invalid_params(e, None))?;
            options.filter = params.selector.to_filter();
            reader.retrieve_many(&keys, &options)
        };
        to_json_result_with_truncation(&output.documents, &output.truncation)
    }

    #[tool(
        description = "View the hierarchical tree structure of the knowledge graph showing how documents are connected via block references. Supports the structural set selector (in / in_any / not_in / max_depth) — when provided, the tree roots are restricted to (or selected from) that set."
    )]
    async fn iwe_tree(
        &self,
        Parameters(params): Parameters<TreeParams>,
    ) -> Result<CallToolResult, McpError> {
        let graph = self.graph.read().await;

        let filter = params.selector.to_filter();
        let explicit_keys: Vec<Key> = params
            .keys
            .filter(|k| !k.is_empty())
            .map(|ks| ks.iter().map(|k| graph.resolve_existing_key(k)).collect())
            .unwrap_or_default();
        require_documents(&graph, &explicit_keys).map_err(|e| McpError::invalid_params(e, None))?;

        let root_keys: Vec<Key> = if let Some(f) = filter {
            let selector_set: HashSet<Key> = query::evaluate(&f, &graph).into_iter().collect();
            if explicit_keys.is_empty() {
                let mut v: Vec<Key> = selector_set.into_iter().collect();
                v.sort();
                v
            } else {
                explicit_keys
                    .into_iter()
                    .filter(|k| selector_set.contains(k))
                    .collect()
            }
        } else if !explicit_keys.is_empty() {
            explicit_keys
        } else {
            graph.root_keys()
        };

        let max_depth = params.depth.unwrap_or(4);
        let mut trees: Vec<TreeNode> = Vec::new();
        for root_key in &root_keys {
            let mut visited: HashSet<Key> = HashSet::new();
            if let Some(node) = build_tree_node(&graph, root_key, max_depth, &mut visited) {
                trees.push(node);
            }
        }
        to_json_result(&trees)
    }

    #[tool(
        description = "Get comprehensive statistics about the knowledge graph including document counts, reference patterns, broken links, and most connected documents"
    )]
    async fn iwe_stats(
        &self,
        Parameters(params): Parameters<StatsParams>,
    ) -> Result<CallToolResult, McpError> {
        let graph = self.graph.read().await;
        if let Some(key) = params.key {
            let key = graph.resolve_existing_key(&key).to_string();
            let all_stats = KeyStatistics::from_graph(&graph);
            let stat = all_stats
                .into_iter()
                .find(|s| s.key == key)
                .ok_or_else(|| {
                    McpError::invalid_params(format!("Document '{}' not found", key), None)
                })?;
            let similar = SimilarityIndex::build(&graph, self.config.search_language())
                .similar(&Key::from_stripped(&key));
            to_json_result(&KeyStatisticsReport {
                stats: stat,
                similar_pages: similar,
            })
        } else {
            let stats = GraphStatistics::from_graph(&graph);
            to_json_result(&stats)
        }
    }

    #[tool(
        description = "Expand all block references into a single flat markdown document. Useful for export or generating a complete view of a document tree"
    )]
    async fn iwe_squash(
        &self,
        Parameters(params): Parameters<SquashParams>,
    ) -> Result<CallToolResult, McpError> {
        let graph = self.graph.read().await;
        let key = graph.resolve_existing_key(&params.key);
        let depth = params.depth.unwrap_or(2);

        if (&*graph).get_node_id(&key).is_none() {
            return Err(McpError::invalid_params(
                format!("Document '{}' not found", params.key),
                None,
            ));
        }

        let squashed: Tree = (&*graph).squash(&key, depth);
        let mut patch = graph.new_patch();
        patch.build_key_from_iter(&key, TreeIter::new(&squashed));
        let content = patch.export_key(&key).unwrap_or_default();
        to_text_result(content)
    }

    #[tool(
        description = "Create a document at an explicit `key` from the complete markdown in `content` — frontmatter block first (when there is one), then the title heading and the body. The content is written verbatim; the server adds nothing and moves nothing. Derive the key from stable metadata (entity name, session date), not the title wording. Pass if_exists: \"skip\" to make retries idempotent. Stats warnings (dangling links, orphans, similar pages) may ride the result; resolve them before ending the session."
    )]
    async fn iwe_create(
        &self,
        Parameters(params): Parameters<CreateParams>,
    ) -> Result<CallToolResult, McpError> {
        if params.content.is_some() && params.template.is_some() {
            return Err(McpError::invalid_params(
                "'content' and 'template' are mutually exclusive: content mode writes the document you pass, template mode composes it from a named template".to_string(),
                None,
            ));
        }
        if params.template.is_some() || params.variables.is_some() || params.frontmatter.is_some() {
            return Err(McpError::invalid_params(
                "template mode is not yet supported; pass the complete document in 'content'"
                    .to_string(),
                None,
            ));
        }

        let key_name = match &params.key {
            Some(k) => {
                if strip_doc_extension(k) != k.as_str() {
                    return Err(McpError::invalid_params(
                        format!("Key '{}' must not include a file extension", k),
                        None,
                    ));
                }
                let key = Key::name(k);
                if key.as_str().is_empty() {
                    return Err(McpError::invalid_params(
                        "Key must not be empty".to_string(),
                        None,
                    ));
                }
                if key_escapes_workspace(key.as_str()) {
                    return Err(escaping_key_error(k));
                }
                if key.has_hidden_or_empty_segment() {
                    return Err(McpError::invalid_params(
                        format!("Key '{k}' has a segment that is empty or starts with '.'"),
                        None,
                    ));
                }
                if self.key_crosses_symlink(&key) {
                    return Err(McpError::invalid_params(
                        format!("Key '{k}' passes through a symbolic link"),
                        None,
                    ));
                }
                key.to_string()
            }
            None => {
                return Err(McpError::invalid_params(
                    "'key' is required: it is the created document's stable identity".to_string(),
                    None,
                ));
            }
        };

        let markdown = match params.content {
            Some(content) if !content.trim().is_empty() => content,
            _ => {
                return Err(McpError::invalid_params(
                    "'content' is required: pass the complete document, frontmatter and title heading included".to_string(),
                    None,
                ))
            }
        };

        let key = Key::name(&key_name);
        let mut graph = self.graph.write().await;

        if (&*graph).get_node_id(&key).is_some() || self.document_file_exists(&key) {
            return match params.if_exists {
                Some(CreateIfExists::Skip) => to_json_result_with_warnings(
                    &CreateResult {
                        key: key_name,
                        created: false,
                    },
                    &[],
                ),
                _ => Err(McpError::invalid_params(
                    format!("Document '{}' already exists", key_name),
                    None,
                )),
            };
        }

        self.ensure_schema_clean(&[(key.clone(), markdown.clone())])?;

        self.persist_changes(&mut graph, &Changes::new().create(key.clone(), markdown))?;

        let warnings = self
            .stats_warnings(
                &graph,
                std::slice::from_ref(&key),
                &[],
                std::slice::from_ref(&key),
            )
            .await;

        to_json_result_with_warnings(
            &CreateResult {
                key: key_name,
                created: true,
            },
            &warnings,
        )
    }

    #[tool(
        description = "Update the full markdown content of an existing document. It does not create documents; use iwe_create for a new one. Stats warnings (dangling links, orphans, similar pages) may ride the result; resolve them before ending the session."
    )]
    async fn iwe_update(
        &self,
        Parameters(params): Parameters<UpdateParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut graph = self.graph.write().await;
        let key = graph.resolve_existing_key(&params.key);

        if (&*graph).get_node_id(&key).is_none() {
            return Err(McpError::invalid_params(
                format!(
                    "Document '{}' not found; iwe_update only changes existing documents, use iwe_create to create it",
                    params.key
                ),
                None,
            ));
        }

        let previous_title = (&*graph)
            .get_key_title(&key)
            .unwrap_or_else(|| params.key.clone());

        self.ensure_schema_clean(&[(key.clone(), params.content.clone())])?;

        self.persist_changes(
            &mut graph,
            &Changes::new().update(key.clone(), params.content.clone()),
        )?;

        let new_title = (&*graph)
            .get_key_title(&key)
            .unwrap_or_else(|| params.key.clone());

        let warnings = self
            .stats_warnings(
                &graph,
                std::slice::from_ref(&key),
                &[],
                std::slice::from_ref(&key),
            )
            .await;

        #[derive(Serialize)]
        struct UpdateResult {
            key: String,
            previous_title: String,
            new_title: String,
        }
        to_json_result_with_warnings(
            &UpdateResult {
                key: params.key,
                previous_title,
                new_title,
            },
            &warnings,
        )
    }

    #[tool(
        description = "Delete a document from the knowledge graph. All block references and inline links to this document in other documents are cleaned up. Stats warnings (dangling links, orphans, similar pages) may ride the result; resolve them before ending the session."
    )]
    async fn iwe_delete(
        &self,
        Parameters(params): Parameters<DeleteParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut graph = self.graph.write().await;
        let key = graph.resolve_existing_key(&params.key);
        let changes = op_delete(&graph, &key).map_err(op_error_to_mcp)?;

        self.ensure_schema_clean(&pending_from_changes(&changes))?;

        let mut warnings = Vec::new();
        if !params.dry_run.unwrap_or(false) {
            self.persist_changes(&mut graph, &changes)?;
            warnings = self.stats_after_delete(&graph, &changes).await;
        }

        to_json_result_with_warnings(&ChangesOutput::from(&changes), &warnings)
    }

    #[tool(
        description = "Run an IWE query/block-selection operation document. `find` and `count` read; `update` mutates frontmatter and blocks (operators $replace, $replaceText, $insertBefore, $insertAfter, $append, $delete); `delete` removes documents. Membership uses the `$content` filter operator; reads project `$content` narrowing, `$blocks`, and `$matches`. Always strict: every mutating application must carry an `expect` guard (document-level `expect` plus one per block operator). Use `find` with `$blocks`/`$matches` to locate targets and learn counts before mutating. Update/delete results may carry stats warnings (dangling links, orphans, similar pages); resolve them before ending the session."
    )]
    async fn iwe_query(
        &self,
        Parameters(params): Parameters<QueryParams>,
    ) -> Result<CallToolResult, McpError> {
        let kind: OperationKind = params.operation.into();
        let op = parse_operation(&params.document, kind)
            .map_err(|e| McpError::invalid_params(format!("invalid operation: {}", e), None))?;

        let violations = strict_guard_violations(&op);
        if !violations.is_empty() {
            return Err(McpError::invalid_params(
                format!(
                    "MCP block operations run strict: every mutating application must carry an `expect` guard; missing: {}. \
                     State the expected count — 1 for a precision edit, {{ min: 1 }} for a bulk edit that must match, {{ min: 0 }} when zero is acceptable.",
                    violations.join(", ")
                ),
                None,
            ));
        }

        let dry_run = params.dry_run.unwrap_or(false);

        match &op {
            Operation::Find(find) => {
                let graph = self.graph.read().await;
                let index = find.search.as_ref().map(|_| {
                    diwe::search_query::build_index(&graph, self.config.search_language())
                });
                let outcome = diwe::search_query::execute(&op, &graph, index.as_ref())
                    .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
                let Outcome::Find { matches } = outcome else {
                    unreachable!("find operation yields a find outcome")
                };
                let documents: Vec<_> = matches.into_iter().map(|m| m.document).collect();
                let mut warnings = Vec::new();
                if let Some(spec) = &find.search
                    && index
                        .as_ref()
                        .map(|idx| diwe::search_query::lexical_has_no_terms(idx, spec))
                        .unwrap_or(false)
                {
                    warnings.push(diwe::search_query::no_terms_warning(spec));
                }
                to_json_result_with_warnings(&documents, &warnings)
            }
            Operation::Count(_) => {
                let graph = self.graph.read().await;
                let outcome = execute(&op, &graph)
                    .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
                let Outcome::Count(count) = outcome else {
                    unreachable!("count operation yields a count outcome")
                };
                to_json_result(&QueryCountOutput { count })
            }
            Operation::Update(_) => {
                let mut graph = self.graph.write().await;
                let outcome = execute(&op, &graph)
                    .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
                let Outcome::Update { changes, .. } = outcome else {
                    unreachable!("update operation yields an update outcome")
                };
                let changed: Vec<ChangeEntry> = changes
                    .iter()
                    .map(|(key, content)| ChangeEntry {
                        key: key.to_string(),
                        content: content.clone(),
                    })
                    .collect();
                self.ensure_schema_clean(&changes)?;
                let mut warnings = Vec::new();
                if !dry_run {
                    let mut updates = Changes::new();
                    for (key, content) in &changes {
                        updates.add_update(key.clone(), content.clone());
                    }
                    self.persist_changes(&mut graph, &updates)?;
                    let touched: Vec<Key> = changes.iter().map(|(key, _)| key.clone()).collect();
                    warnings = self.stats_warnings(&graph, &touched, &[], &touched).await;
                }
                to_json_result_with_warnings(&QueryUpdateOutput { dry_run, changed }, &warnings)
            }
            Operation::Delete(_) => {
                let mut graph = self.graph.write().await;
                let outcome = execute(&op, &graph)
                    .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
                let Outcome::Delete { removed } = outcome else {
                    unreachable!("delete operation yields a delete outcome")
                };
                let combined = delete_all(&graph, &removed).map_err(op_error_to_mcp)?;
                self.ensure_schema_clean(&pending_from_changes(&combined))?;
                let mut warnings = Vec::new();
                if !dry_run {
                    self.persist_changes(&mut graph, &combined)?;
                    warnings = self.stats_after_delete(&graph, &combined).await;
                }
                to_json_result_with_warnings(&ChangesOutput::from(&combined), &warnings)
            }
        }
    }

    #[tool(
        description = "Rename a document key. All block references and inline links across the entire graph are updated to point to the new key"
    )]
    async fn iwe_rename(
        &self,
        Parameters(params): Parameters<RenameParams>,
    ) -> Result<CallToolResult, McpError> {
        let new_key = Key::name(&params.new_key);
        if key_escapes_workspace(new_key.as_str()) {
            return Err(escaping_key_error(&params.new_key));
        }
        let mut graph = self.graph.write().await;
        let old_key = graph.resolve_existing_key(&params.old_key);
        let changes = op_rename(&graph, &old_key, &new_key).map_err(op_error_to_mcp)?;

        self.ensure_schema_clean(&pending_from_changes(&changes))?;

        if !params.dry_run.unwrap_or(false) {
            self.persist_changes(&mut graph, &changes)?;
        }

        to_json_result(&ChangesOutput::from(&changes))
    }

    #[tool(
        description = "Extract a section from a document into a new standalone document. The original section is replaced with a block reference. Use list mode to discover sections first"
    )]
    async fn iwe_extract(
        &self,
        Parameters(params): Parameters<ExtractParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut graph = self.graph.write().await;
        let source_key = graph.resolve_existing_key(&params.key);

        if (&*graph).get_node_id(&source_key).is_none() {
            return Err(McpError::invalid_params(
                format!("Document '{}' not found", params.key),
                None,
            ));
        }

        let tree = (&*graph).collect(&source_key);

        if params.list.unwrap_or(false) {
            let sections: Vec<SectionEntry> = sections(&tree)
                .into_iter()
                .map(|section| SectionEntry {
                    block_number: section.number,
                    title: section.title,
                })
                .collect();
            return to_json_result(&sections);
        }

        let section = match select_section(&tree, params.section.as_deref(), params.block) {
            Ok(section) => section,
            Err(SelectError::NotFound(query)) => {
                return Err(McpError::invalid_params(
                    format!("No section matches '{}'", query),
                    None,
                ));
            }
            Err(SelectError::Ambiguous(query, matches)) => {
                return Err(McpError::invalid_params(
                    format!(
                        "Multiple sections match '{}': {}",
                        query,
                        matches
                            .iter()
                            .map(|section| section.title.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    None,
                ));
            }
            Err(SelectError::OutOfRange(block, len)) => {
                return Err(McpError::invalid_params(
                    format!("Block number {} out of range (1-{})", block, len),
                    None,
                ));
            }
            Err(SelectError::NoSelector) => {
                return Err(McpError::invalid_params(
                    "Must specify section, block, or list",
                    None,
                ));
            }
        };

        let section_id = section.id;

        let config = self.extract_config(params.action.as_deref())?;
        let changes = match params.new_key.as_deref() {
            Some(requested) => {
                let new_key = Key::name(requested);
                if key_escapes_workspace(new_key.as_str()) {
                    return Err(escaping_key_error(requested));
                }
                extract_to_key(
                    &graph,
                    &source_key,
                    section_id,
                    &new_key,
                    config.link_type.as_ref(),
                )
            }
            None => op_extract(
                &graph,
                &source_key,
                section_id,
                &config,
                std::time::SystemTime::now(),
            ),
        }
        .map_err(op_error_to_mcp)?;

        self.ensure_schema_clean(&pending_from_changes(&changes))?;

        if !params.dry_run.unwrap_or(false) {
            self.persist_changes(&mut graph, &changes)?;
        }

        to_json_result(&ChangesOutput::from(&changes))
    }

    #[tool(
        description = "Replace a block reference with the actual content of the referenced document. Use list mode to discover block references first"
    )]
    async fn iwe_inline(
        &self,
        Parameters(params): Parameters<InlineParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut graph = self.graph.write().await;
        let source_key = graph.resolve_existing_key(&params.key);

        if (&*graph).get_node_id(&source_key).is_none() {
            return Err(McpError::invalid_params(
                format!("Document '{}' not found", params.key),
                None,
            ));
        }

        let tree = (&*graph).collect(&source_key);

        if params.list.unwrap_or(false) {
            let refs: Vec<ReferenceEntry> = references(&tree, graph.key_index())
                .into_iter()
                .map(|reference| ReferenceEntry {
                    block_number: reference.number,
                    key: reference.key.to_string(),
                    title: reference.title,
                })
                .collect();
            return to_json_result(&refs);
        }

        let reference = match select_reference(
            &tree,
            graph.key_index(),
            params.reference.as_deref(),
            params.block,
        ) {
            Ok(reference) => reference,
            Err(SelectError::NotFound(query)) => {
                return Err(McpError::invalid_params(
                    format!("No reference matches '{}'", query),
                    None,
                ));
            }
            Err(SelectError::Ambiguous(query, matches)) => {
                return Err(McpError::invalid_params(
                    format!(
                        "Multiple references match '{}': {}",
                        query,
                        matches
                            .iter()
                            .map(|reference| reference.key.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    None,
                ));
            }
            Err(SelectError::OutOfRange(block, len)) => {
                return Err(McpError::invalid_params(
                    format!("Block number {} out of range (1-{})", block, len),
                    None,
                ));
            }
            Err(SelectError::NoSelector) => {
                return Err(McpError::invalid_params(
                    "Must specify reference, block, or list",
                    None,
                ));
            }
        };

        let ref_id = reference.id;

        let inline_type = if params.as_quote.unwrap_or(false) {
            diwe::config::InlineType::Quote
        } else {
            diwe::config::InlineType::Section
        };

        let config = InlineConfig {
            inline_type,
            keep_target: params.keep_target.unwrap_or(false),
        };

        let changes = op_inline(&graph, &source_key, ref_id, &config).map_err(op_error_to_mcp)?;

        self.ensure_schema_clean(&pending_from_changes(&changes))?;

        if !params.dry_run.unwrap_or(false) {
            self.persist_changes(&mut graph, &changes)?;
        }

        to_json_result(&ChangesOutput::from(&changes))
    }

    #[tool(
        description = "Normalize all document formatting across the knowledge graph. Re-parses and re-writes all documents to ensure consistent formatting"
    )]
    async fn iwe_normalize(&self) -> Result<CallToolResult, McpError> {
        let mut graph = self.graph.write().await;
        let state = graph.export();
        let original_count = state.len();

        let mut updates = Changes::new();
        if self.base_path.is_some() {
            for (key_str, normalized_content) in state {
                let key = Key::from_stripped(&key_str);
                if self.read_file(&key).as_deref() != Some(normalized_content.as_str()) {
                    updates.add_update(key, normalized_content);
                }
            }
        }
        let changed = updates.updates.len();
        self.persist_changes(&mut graph, &updates)?;

        #[derive(Serialize)]
        struct NormalizeResult {
            total: usize,
            normalized: usize,
        }
        to_json_result(&NormalizeResult {
            total: original_count,
            normalized: changed,
        })
    }

    #[tool(
        description = "Attach a document as a block reference in one or more target documents determined by configured attach actions. Each target key is derived from the action's key_template (e.g. daily/{{today}}). The `to` field accepts a list of action names; the source is attached under each resolved target. Targets that already contain the source are silently skipped. Use list mode to discover available attach actions."
    )]
    async fn iwe_attach(
        &self,
        Parameters(params): Parameters<AttachParams>,
    ) -> Result<CallToolResult, McpError> {
        if params.list.unwrap_or(false) {
            let mut entries: Vec<AttachActionEntry> = Vec::new();
            for (name, action) in &self.config.actions {
                if let ActionDefinition::Attach(attach) = action {
                    let target_key =
                        self.render_key_template(&attach.key_template)
                            .map_err(|e| {
                                McpError::invalid_params(format!("action '{}': {}", name, e), None)
                            })?;
                    entries.push(AttachActionEntry {
                        name: name.clone(),
                        title: attach.title.clone(),
                        target_key,
                    });
                }
            }
            return to_json_result(&entries);
        }

        if params.to.is_empty() {
            return Err(McpError::invalid_params(
                "'to' is required when not in list mode (pass one or more action names)"
                    .to_string(),
                None,
            ));
        }
        let source_key_str = params.key.as_deref().ok_or_else(|| {
            McpError::invalid_params("'key' is required when not in list mode".to_string(), None)
        })?;

        let mut graph = self.graph.write().await;

        let source_key = graph.resolve_existing_key(source_key_str);
        if (&*graph).get_node_id(&source_key).is_none() {
            return Err(McpError::invalid_params(
                format!("Document '{}' not found", source_key_str),
                None,
            ));
        }

        let reference_text = (&*graph)
            .get_key_title(&source_key)
            .unwrap_or_else(|| source_key_str.to_string());

        let mut combined = Changes::new();

        for action_name in &params.to {
            let attach = match self.config.actions.get(action_name) {
                Some(ActionDefinition::Attach(a)) => a,
                Some(_) => {
                    return Err(McpError::invalid_params(
                        format!("Action '{}' is not an attach action", action_name),
                        None,
                    ));
                }
                None => {
                    return Err(McpError::invalid_params(
                        format!("Action '{}' not found", action_name),
                        None,
                    ));
                }
            };

            let target_key = graph.resolve_existing_key(
                &self
                    .render_key_template(&attach.key_template)
                    .map_err(|e| {
                        McpError::invalid_params(format!("action '{}': {}", action_name, e), None)
                    })?,
            );

            match attach_reference(&graph, &target_key, &source_key, &reference_text) {
                AttachTarget::AlreadyAttached => continue,
                AttachTarget::Update(content) => {
                    combined.add_update(target_key.clone(), content);
                }
                AttachTarget::Create(body) => {
                    let document = self
                        .render_document_template(&attach.document_template, &body)
                        .map_err(|e| {
                            McpError::invalid_params(
                                format!("action '{}': {}", action_name, e),
                                None,
                            )
                        })?;
                    combined.add_create(target_key.clone(), document);
                }
            }
        }

        self.ensure_schema_clean(&pending_from_changes(&combined))?;

        if !params.dry_run.unwrap_or(false) {
            self.persist_changes(&mut graph, &combined)?;
        }

        to_json_result(&ChangesOutput::from(&combined))
    }
}

fn build_tree_node(
    graph: &Graph,
    key: &Key,
    max_depth: u8,
    visited: &mut HashSet<Key>,
) -> Option<TreeNode> {
    graph.get_node_id(key)?;

    let title = graph.get_ref_text(key).unwrap_or_default();
    let key_str = key.to_string();

    if visited.contains(key) {
        return Some(TreeNode {
            key: key_str,
            title,
            children: vec![],
        });
    }
    visited.insert(key.clone());

    let children = if max_depth > 1 {
        let ref_node_ids = graph.get_inclusion_edges_in(key);
        let mut refs: Vec<Key> = ref_node_ids
            .iter()
            .filter_map(|id| graph.reference_target_key(*id))
            .collect();
        refs.sort();
        refs.into_iter()
            .filter_map(|ref_key| build_tree_node(graph, &ref_key, max_depth - 1, visited))
            .collect()
    } else {
        vec![]
    };

    Some(TreeNode {
        key: key_str,
        title,
        children,
    })
}

#[prompt_router]
impl IweServer {
    #[prompt(
        name = "explore",
        description = "Start exploring the knowledge graph. Provides an overview of size, structure, root entry points, broken links, and orphaned documents"
    )]
    async fn explore(&self) -> Result<GetPromptResult, McpError> {
        let graph = self.graph.read().await;
        let stats = GraphStatistics::from_graph(&graph);
        let stats_json = serde_json::to_string_pretty(&stats).unwrap_or_else(|_| "{}".to_string());

        let messages = vec![PromptMessage::new_text(
            Role::User,
            format!(
                "Here is an overview of the IWE knowledge graph.\n\n## Statistics\n\n```json\n{}\n```\n\nExplore the graph using iwe_retrieve to read documents, iwe_find to search, and iwe_tree to navigate the structure.",
                stats_json
            ),
        )];

        Ok(GetPromptResult::new(messages).with_description("Overview of the IWE knowledge graph"))
    }

    #[prompt(
        name = "review",
        description = "Review a specific document within its graph context — its content, parents, children, and backlinks"
    )]
    async fn review(
        &self,
        Parameters(args): Parameters<ReviewPromptArgs>,
    ) -> Result<GetPromptResult, McpError> {
        let graph = self.graph.read().await;
        let key = graph.resolve_existing_key(&args.key);
        require_documents(&graph, std::slice::from_ref(&key))
            .map_err(|e| McpError::invalid_params(e, None))?;
        let reader = DocumentReader::new(&graph);
        let output = reader.retrieve(
            &key,
            &RetrieveOptions {
                includes: 2,
                included_by: 2,
                backlinks: true,
                ..Default::default()
            },
        );
        let json =
            serde_json::to_string_pretty(&output.documents).unwrap_or_else(|_| "[]".to_string());

        let messages = vec![PromptMessage::new_text(
            Role::User,
            format!(
                "Review this document and its context in the knowledge graph:\n\n```json\n{}\n```\n\nConsider: Is it well-placed in the graph? Are there missing links? Is the content clear and well-structured? What sections might be extracted into separate documents?",
                json
            ),
        )];

        Ok(GetPromptResult::new(messages)
            .with_description(format!("Review of document '{}'", args.key)))
    }

    #[prompt(
        name = "refactor",
        description = "Analyze a section of the knowledge graph and suggest restructuring using extract, inline, and rename operations"
    )]
    async fn refactor(
        &self,
        Parameters(args): Parameters<RefactorPromptArgs>,
    ) -> Result<GetPromptResult, McpError> {
        let graph = self.graph.read().await;
        let key = graph.resolve_existing_key(&args.key);
        require_documents(&graph, std::slice::from_ref(&key))
            .map_err(|e| McpError::invalid_params(e, None))?;
        let reader = DocumentReader::new(&graph);
        let output = reader.retrieve(
            &key,
            &RetrieveOptions {
                includes: 3,
                included_by: 1,
                backlinks: true,
                ..Default::default()
            },
        );
        let json =
            serde_json::to_string_pretty(&output.documents).unwrap_or_else(|_| "[]".to_string());

        let messages = vec![PromptMessage::new_text(
            Role::User,
            format!(
                "Analyze this document tree and suggest restructuring:\n\n```json\n{}\n```\n\nIdentify documents that are too large (should be extracted with iwe_extract), too small (should be inlined with iwe_inline), poorly named (should be renamed with iwe_rename), or missing connections. Propose a sequence of operations to improve the structure.",
                json
            ),
        )];

        Ok(GetPromptResult::new(messages)
            .with_description(format!("Refactoring analysis for '{}'", args.key)))
    }
}

const UNPUBLISHED_ARGUMENTS: &[(&str, &[&str])] =
    &[("iwe_create", &["template", "variables", "frontmatter"])];

fn declared_arguments(tool: &Tool) -> Vec<&str> {
    let mut declared: Vec<&str> = tool
        .input_schema
        .get("properties")
        .and_then(|properties| properties.as_object())
        .map(|properties| properties.keys().map(String::as_str).collect())
        .unwrap_or_default();
    declared.sort_unstable();
    declared
}

fn accepts_any_argument(tool: &Tool) -> bool {
    tool.input_schema
        .get("additionalProperties")
        .is_some_and(|value| value != &serde_json::Value::Bool(false))
}

fn reject_undeclared_arguments(tool: &Tool, arguments: &JsonObject) -> Result<(), McpError> {
    if accepts_any_argument(tool) {
        return Ok(());
    }
    let declared = declared_arguments(tool);
    let unpublished = UNPUBLISHED_ARGUMENTS
        .iter()
        .find(|(name, _)| *name == tool.name)
        .map_or(&[][..], |(_, arguments)| *arguments);
    let mut undeclared: Vec<&str> = arguments
        .keys()
        .map(String::as_str)
        .filter(|argument| !declared.contains(argument) && !unpublished.contains(argument))
        .collect();
    if undeclared.is_empty() {
        return Ok(());
    }
    undeclared.sort_unstable();
    Err(McpError::invalid_params(
        format!(
            "{} does not accept argument(s) {}; accepted: {}",
            tool.name,
            undeclared.join(", "),
            declared.join(", ")
        ),
        None,
    ))
}

#[tool_handler]
#[prompt_handler]
impl ServerHandler for IweServer {
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let router = Self::tool_router();
        if let (Some(tool), Some(arguments)) = (router.get(&request.name), &request.arguments) {
            reject_undeclared_arguments(tool, arguments)?;
        }
        router
            .call(ToolCallContext::new(self, request, context))
            .await
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_prompts()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new("iwe", env!("CARGO_PKG_VERSION")))
        .with_instructions(server_instructions(self.instructions.as_deref()))
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        let graph = self.graph.read().await;
        let mut resources = vec![
            Resource::new("iwe://tree", "tree")
                .with_description("Full document tree structure")
                .with_mime_type("application/json"),
            Resource::new("iwe://stats", "stats")
                .with_description("Aggregate graph statistics")
                .with_mime_type("application/json"),
            Resource::new("iwe://config", "config")
                .with_description("Project configuration: markdown options, templates, actions")
                .with_mime_type("application/json"),
        ];

        for key in graph.keys().iter().take(100) {
            let title = (&*graph)
                .get_key_title(key)
                .unwrap_or_else(|| key.to_string());
            resources.push(
                Resource::new(format!("iwe://documents/{}", key), title)
                    .with_mime_type("text/markdown"),
            );
        }

        Ok(ListResourcesResult::with_all_items(resources))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        let uri = &request.uri;
        let graph = self.graph.read().await;

        if uri == "iwe://tree" {
            let root_keys = graph.root_keys();

            let mut trees: Vec<TreeNode> = Vec::new();
            for root_key in &root_keys {
                let mut visited: HashSet<Key> = HashSet::new();
                if let Some(node) = build_tree_node(&graph, root_key, 4, &mut visited) {
                    trees.push(node);
                }
            }
            let json = serde_json::to_string_pretty(&trees)
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;
            return Ok(
                ReadResourceResult::new(vec![ResourceContents::text(json, uri.clone())]).into(),
            );
        }

        if uri == "iwe://stats" {
            let stats = GraphStatistics::from_graph(&graph);
            let json = serde_json::to_string_pretty(&stats)
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;
            return Ok(
                ReadResourceResult::new(vec![ResourceContents::text(json, uri.clone())]).into(),
            );
        }

        if uri == "iwe://config" {
            let config_view = ConfigResource::from_config(&self.config, self)
                .map_err(|e| McpError::internal_error(e, None))?;
            let json = serde_json::to_string_pretty(&config_view)
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;
            return Ok(
                ReadResourceResult::new(vec![ResourceContents::text(json, uri.clone())]).into(),
            );
        }

        if let Some(key_str) = uri.strip_prefix("iwe://documents/") {
            let key = graph.resolve_existing_key(key_str);
            if !graph.has_key(&key) {
                return Err(McpError::resource_not_found(
                    format!("Document '{}' not found", key_str),
                    None,
                ));
            }
            let content = graph.to_markdown(&key);
            return Ok(
                ReadResourceResult::new(vec![ResourceContents::text(content, uri.clone())]).into(),
            );
        }

        Err(McpError::resource_not_found(
            format!("Unknown resource: {}", uri),
            None,
        ))
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, McpError> {
        Ok(ListResourceTemplatesResult::with_all_items(vec![
            ResourceTemplate::new("iwe://documents/{key}", "document")
                .with_description("A document in the knowledge graph by key")
                .with_mime_type("text/markdown"),
        ]))
    }
}

impl IweServer {
    pub fn new(project_path: &str, configuration: &Configuration) -> Self {
        let root = PathBuf::from_str(project_path).expect("valid path");
        let workspace = workspace_path_in(&root, configuration);
        let state = new_for_path(&workspace, configuration.format);
        let graph = Graph::from_state(
            &state,
            false,
            configuration.format_options(),
            configuration.workspace.frontmatter_document_title.clone(),
        )
        .with_collator(TitleCollator::for_locale(
            configuration.workspace.locale.as_deref(),
        ));
        Self {
            graph: Arc::new(RwLock::new(graph)),
            base_path: Some(workspace),
            project_path: Some(root),
            config: configuration.clone(),
            index: Arc::new(Mutex::new(None)),
            seen: Arc::new(Mutex::new(HashSet::new())),
            instructions: None,
        }
    }

    pub fn with_instructions(mut self, instructions: String) -> Self {
        self.instructions = Some(instructions);
        self
    }

    pub fn from_documents(documents: Vec<(&str, &str)>) -> Self {
        Self::from_documents_with_config(documents, Configuration::default())
    }

    pub fn from_documents_with_config(documents: Vec<(&str, &str)>, config: Configuration) -> Self {
        let state = new_from_hashmap(
            documents
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<HashMap<String, String>>(),
        );
        let graph = Graph::from_state(&state, true, config.format_options(), None).with_collator(
            TitleCollator::for_locale(config.workspace.locale.as_deref()),
        );
        Self {
            graph: Arc::new(RwLock::new(graph)),
            base_path: None,
            project_path: None,
            config,
            index: Arc::new(Mutex::new(None)),
            seen: Arc::new(Mutex::new(HashSet::new())),
            instructions: None,
        }
    }

    fn apply_changes(graph: &mut Graph, changes: &Changes) {
        for key in &changes.removes {
            graph.remove_document(key.clone());
        }
        for (key, markdown) in &changes.creates {
            graph.insert_document(key.clone(), markdown.clone());
        }
        for (key, markdown) in &changes.updates {
            graph.update_document(key.clone(), markdown.clone());
        }
    }

    fn ensure_schema_clean(&self, docs: &[(Key, String)]) -> Result<(), McpError> {
        let result = match &self.project_path {
            Some(root) => validate_pending_documents_in(&schemas_dir_in(root), &self.config, docs),
            None => validate_pending_documents(&self.config, docs),
        };
        match result {
            Ok(run) if run.reports.is_empty() => Ok(()),
            Ok(run) => Err(schema_violation_error(&run.reports)),
            Err(errors) => Err(McpError::invalid_params(
                format!("schema configuration error: {}", errors.join("; ")),
                None,
            )),
        }
    }

    async fn stats_warnings(
        &self,
        graph: &Graph,
        upserts: &[Key],
        removes: &[Key],
        targets: &[Key],
    ) -> Vec<String> {
        let mut index_guard = self.index.lock().await;
        if index_guard.is_none() {
            *index_guard = Some(build_index(graph, self.config.search_language()));
        } else {
            let index = index_guard.as_mut().expect("index present");
            for key in removes {
                index.remove(key);
            }
            for key in upserts {
                index.upsert(key.clone(), corpus_text(graph, key));
            }
        }
        let index = index_guard.as_ref().expect("index present");
        let findings = mutation_findings(graph, index, targets);
        drop(index_guard);

        let mut seen = self.seen.lock().await;
        findings
            .into_iter()
            .filter(|finding| seen.insert(finding.clone()))
            .map(|finding| finding.render())
            .collect()
    }

    async fn stats_after_delete(&self, graph: &Graph, changes: &Changes) -> Vec<String> {
        let neighbors: Vec<Key> = changes.updates.iter().map(|(key, _)| key.clone()).collect();
        self.stats_warnings(graph, &neighbors, &changes.removes, &[])
            .await
    }

    fn document_path(&self, key: &Key) -> Option<PathBuf> {
        let base_path = self.base_path.as_ref()?;
        let extension = self.config.format.extension();
        workspace_document_path(base_path, key.as_str(), extension).ok()
    }

    fn key_crosses_symlink(&self, key: &Key) -> bool {
        self.base_path.as_ref().is_some_and(|base_path| {
            let file_name = format!("{}.{}", key, self.config.format.extension());
            path_crosses_symlink(base_path, &base_path.join(file_name))
        })
    }

    fn document_file_exists(&self, key: &Key) -> bool {
        self.document_path(key)
            .is_some_and(|file_path| file_path.exists())
    }

    fn read_file(&self, key: &Key) -> Option<String> {
        std::fs::read_to_string(self.document_path(key)?).ok()
    }

    fn write_changes(&self, changes: &Changes) -> std::io::Result<()> {
        match &self.base_path {
            Some(base_path) => diwe::fs::apply_changes(changes, base_path, self.config.format),
            None => Ok(()),
        }
    }

    fn persist_changes(&self, graph: &mut Graph, changes: &Changes) -> Result<(), McpError> {
        if let Err(error) = self.write_changes(changes) {
            if let Some(base_path) = &self.base_path {
                let keys = changes
                    .removes
                    .iter()
                    .chain(changes.creates.iter().map(|(key, _)| key))
                    .chain(changes.updates.iter().map(|(key, _)| key));
                for key in keys {
                    reload_document_from_disk(graph, base_path, self.config.format, key);
                }
            }
            return Err(write_error_to_mcp(error));
        }
        Self::apply_changes(graph, changes);
        Ok(())
    }

    pub fn start_watching(&self) {
        if let Some(base_path) = &self.base_path {
            watcher::start(self.graph.clone(), base_path.clone(), self.config.format);
        }
    }

    fn extract_config(&self, action_name: Option<&str>) -> Result<ExtractConfig, McpError> {
        let Some(name) = action_name else {
            return Ok(ExtractConfig::default());
        };
        let extract = match self.config.actions.get(name) {
            Some(ActionDefinition::Extract(extract)) => extract,
            Some(_) => {
                return Err(McpError::invalid_params(
                    format!("Action '{}' is not an extract action", name),
                    None,
                ));
            }
            None => {
                return Err(McpError::invalid_params(
                    format!("Action '{}' not found", name),
                    None,
                ));
            }
        };
        Ok(ExtractConfig {
            key_template: extract.key_template.clone(),
            link_type: extract.link_type.clone(),
            key_date_format: self
                .config
                .workspace
                .date_format
                .clone()
                .unwrap_or_else(|| DEFAULT_KEY_DATE_FORMAT.to_string()),
            locale: get_locale(self.config.workspace.locale.as_deref()),
        })
    }

    fn render_key_template(&self, template: &str) -> Result<String, String> {
        let now = Local::now();
        let date_format = self
            .config
            .workspace
            .date_format
            .as_deref()
            .unwrap_or(DEFAULT_KEY_DATE_FORMAT);
        let formatted = now.format(date_format).to_string();
        Environment::new()
            .template_from_str(template)
            .map_err(|e| format!("invalid key template: {}", e))?
            .render(context! {
                today => &formatted,
                now => &formatted,
            })
            .map_err(|e| format!("key template rendering failed: {}", e))
    }

    fn render_document_template(&self, template: &str, content: &str) -> Result<String, String> {
        let now = Local::now();
        let date_format = self
            .config
            .markdown
            .date_format
            .as_deref()
            .unwrap_or("%b %d, %Y");
        let formatted = now.format(date_format).to_string();
        Environment::new()
            .template_from_str(template)
            .map_err(|e| format!("invalid document template: {}", e))?
            .render(context! {
                today => &formatted,
                now => &formatted,
                content => content,
            })
            .map_err(|e| format!("document template rendering failed: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::task::JoinHandle;

    fn spawn_retrieve(server: &IweServer) -> JoinHandle<Result<CallToolResult, McpError>> {
        let server = server.clone();
        tokio::spawn(async move {
            let params = serde_json::from_value(serde_json::json!({"keys": ["note"]}))
                .expect("retrieve params");
            server.iwe_retrieve(Parameters(params)).await
        })
    }

    #[tokio::test]
    async fn a_read_runs_while_another_read_holds_the_graph() {
        let server = IweServer::from_documents(vec![("note", "# Note\n")]);
        let _guard = server.graph.read().await;

        let result = tokio::time::timeout(Duration::from_secs(5), spawn_retrieve(&server))
            .await
            .expect("read completes")
            .expect("task joins");

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn a_read_waits_while_a_write_holds_the_graph() {
        let server = IweServer::from_documents(vec![("note", "# Note\n")]);
        let guard = server.graph.write().await;
        let mut handle = spawn_retrieve(&server);

        let waited = tokio::time::timeout(Duration::from_millis(200), &mut handle).await;
        assert!(waited.is_err());

        drop(guard);
        let result = handle.await.expect("task joins");
        assert!(result.is_ok());
    }
}
