#[cfg(target_env = "musl")]
use mimalloc::MiMalloc;

#[cfg(target_env = "musl")]
#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

use std::env;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;
use std::time::SystemTime;

use clap::{Args, CommandFactory, Parser, Subcommand};
use clap_complete::generate;
use clap_complete_nushell::Nushell;

mod help;
use itertools::Itertools;

use diwe::config::{
    ActionDefinition, Configuration, IWE_MARKER, InlineType, LinkType, TemplateDates, load_config,
};
use diwe::fs::{key_escapes_workspace, workspace_document_path, write_file_if_changed};
use diwe::schema::{
    explain_documents, explain_documents_against_file, pending_from_changes, render_reports_text,
    validate_pending_documents,
};
use diwe::search_query::build_index;
use diwe::stats::{
    DEFAULT_SIMILARITY_THRESHOLD, KeyStatisticsReport, SimilarityIndex, graph_findings,
    mutation_findings,
};
use diwe::tokens::Truncation;
use diwe::{graph_from_path, require_documents};
use iwe::export::{dot_details_exporter, dot_exporter, graph_data};
use iwe::filter_args::FilterArgs;
use iwe::find::{DocumentFinder, FindOptions};
use iwe::init::{InitOptions, Overrides, current_root, init_workspace};
use iwe::internal::claude::{
    CompleteOptions, EnableOptions, SessionOptions, StageOptions, digest_claude_transcript,
    enable_memory, enter_memory_store, policy_report, post_tool_report, prompt_body,
    read_hook_payload, render_memory_index, session_adopt, session_brief, session_complete,
    session_inbox, session_list, session_read, session_stage,
};
use iwe::new::{
    BODY_VARIABLE, ContentOptions, CreateOptions, DocumentCreator, IfExists, LEGACY_BODY_VARIABLE,
    PreparedDocument, RESERVED_VARIABLES, TITLE_VARIABLE, Variables, normalize_content, read_stdin,
    read_stdin_if_available, write_new_file,
};
use iwe::projection_args::{parse_projection_extend, parse_projection_replace};
use iwe::render::{FindBlockRenderer, RetrieveRenderer};
use iwe::retrieve::{DocumentReader, RetrieveOptions};
use iwe::stats::{GraphStatistics, render_stats};
use liwe::collation::TitleCollator;
use liwe::graph::{Graph, GraphContext};
use liwe::locale::get_locale;
use liwe::model::tree::TreeIter;
use liwe::model::{Frontmatter, Key, split_raw_frontmatter};
use liwe::operations::{
    AttachTarget, Changes, ExtractConfig, InlineConfig, SelectError, attach_reference, delete_all,
    extract as op_extract, extract_to_key, inline as op_inline, references, rename as op_rename,
    sections, select_reference, select_section,
};
use liwe::query::block::{
    BlockOp, BlockPredicate, BlockRegex, MatchesSource, parse_block_predicate,
};
use liwe::query::{
    Collation, FieldPath, Filter, Projection as QueryProjection, ProjectionField, ProjectionSource,
    Sort as QuerySort, SortDir, check_path_segments, current_query_schema,
};

use log::{debug, error, info};

const BIN_NAME: &str = "iwe";

#[derive(Debug, Parser)]
#[clap(
    name = BIN_NAME,
    bin_name = BIN_NAME,
    version,
    after_help = "Run 'iwe docs' for the built-in query language, configuration, and document schema references."
)]
pub struct App {
    #[clap(flatten)]
    global_opts: GlobalOpts,

    #[clap(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Init(Init),
    Create(Create),
    New(New),
    Retrieve(Retrieve),
    Find(Find),
    Count(Count),
    Normalize(Normalize),
    Tree(TreeArgs),
    Squash(Squash),
    Export(Export),
    Schema(Schema),
    Stats(Stats),
    Rename(Rename),
    Delete(Delete),
    Extract(Extract),
    Inline(Inline),
    Update(Update),
    Attach(Attach),
    Completions(Completions),
    Docs(Docs),
    #[clap(hide = true)]
    Internal(Internal),
}

#[derive(Debug, Args)]
#[clap(
    hide = true,
    about = "Unstable helper commands, no compatibility guarantee"
)]
struct Internal {
    #[command(subcommand)]
    command: InternalCommand,
}

#[derive(Debug, Subcommand)]
enum InternalCommand {
    Claude(InternalClaude),
}

#[derive(Debug, Args)]
#[clap(about = "Claude Code integration commands")]
struct InternalClaude {
    #[command(subcommand)]
    command: ClaudeCommand,
}

#[derive(Debug, Subcommand)]
enum ClaudeCommand {
    Digest(ClaudeDigest),
    Enable(ClaudeEnable),
    Hook(ClaudeHook),
    Session(ClaudeSession),
    Prompt(ClaudePrompt),
    Policy(ClaudePolicy),
}

#[derive(Debug, Args)]
#[clap(
    about = "Check the MEMORY.md policy document against the shape this binary reads: \
             the frontmatter knobs and the sections a distill or reflect run follows. \
             Exit codes: 0 well-formed, 1 problems reported."
)]
struct ClaudePolicy {}

#[derive(Debug, Args)]
#[clap(
    about = "Print the instructions a memory skill or agent follows, so the plugin ships \
             only frontmatter and the text always matches this binary's commands"
)]
struct ClaudePrompt {
    #[clap(value_enum, help = "Which instructions to print")]
    name: PromptName,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum PromptName {
    Init,
    Distill,
    Reflect,
}

impl PromptName {
    fn as_str(self) -> &'static str {
        match self {
            PromptName::Init => "init",
            PromptName::Distill => "distill",
            PromptName::Reflect => "reflect",
        }
    }
}

#[derive(Debug, Args)]
#[clap(
    about = "Make the workspace at ROOT (default: the current directory) memory-enabled: \
             run `iwe init --defaults` if needed and write the MEMORY.md policy document. \
             Exit codes: 0 enabled, 2 already enabled, 1 error."
)]
struct ClaudeEnable {
    #[clap(help = "Workspace root; defaults to the current directory")]
    root: Option<PathBuf>,

    #[clap(
        long,
        conflicts_with = "body",
        help = "Install the optional typed ontology (templates, schemas, a daily hub) and use its policy body"
    )]
    typed: bool,

    #[clap(long, help = "Also write the queries cookbook document")]
    queries: bool,

    #[clap(
        long,
        help = "File whose content becomes the policy body, verbatim; the created frontmatter is added here. \
                Installs no schema — pass this store's own with --schema, bound in --config; \
                refused when the body passes --strict and nothing binds"
    )]
    body: Option<PathBuf>,

    #[clap(
        long,
        conflicts_with = "typed",
        help = "TOML file appended to .iwe/config.toml — a composed ontology's templates, \
                schemas and actions; refused on a table clash, rolled back if the result does not parse"
    )]
    config: Option<PathBuf>,

    #[clap(
        long = "schema",
        conflicts_with = "typed",
        help = "Schema YAML file installed into .iwe/schemas/; repeatable"
    )]
    schemas: Vec<PathBuf>,

    #[clap(
        long,
        help = "YAML file of knobs written into the policy's frontmatter, verbatim — \
                `distill`, `injection`"
    )]
    knobs: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[clap(
    about = "The sessions this workspace has had, and what memory has read of them: \
             the reads and the completions the foreground distill flow runs"
)]
struct ClaudeSession {
    #[command(subcommand)]
    command: SessionCommand,
}

#[derive(Debug, Subcommand)]
enum SessionCommand {
    Brief(SessionBrief),
    List(SessionList),
    Read(SessionRead),
    Stage(SessionStage),
    Inbox(SessionInbox),
    Complete(SessionComplete),
    Adopt(SessionAdopt),
}

#[derive(Debug, Args)]
#[clap(
    about = "Print what a distill run needs before its first proposal: the MEMORY.md policy \
             and whether it carries the sections and commands this binary reads, the filter \
             that selects this store's knowledge documents, the frontmatter they carry, the \
             most recent of them, and the proposals the user has recently turned down"
)]
struct SessionBrief {}

#[derive(Debug, Args)]
#[clap(
    about = "List this project's sessions newest first: how much of each is still undistilled, \
             how many user turns that span carries, and whether it is the current conversation, \
             another live one, pending, distilled or adopted"
)]
struct SessionList {
    #[clap(long, help = "List the distilled and adopted sessions too")]
    all: bool,

    #[clap(long, help = "Directory holding the session transcripts")]
    transcripts: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[clap(
    about = "Print a bounded digest of one session's undistilled span, so a long transcript \
             is read a window at a time"
)]
struct SessionRead {
    #[clap(help = "Session id to read; defaults to the current session")]
    session: Option<String>,

    #[clap(
        long,
        help = "Start at this line; defaults to the line this session is distilled through"
    )]
    from: Option<usize>,

    #[clap(
        long = "max-chars",
        help = "Character budget for the digest; defaults to distill.max_chunk_size (25000)"
    )]
    max_chars: Option<usize>,

    #[clap(long, help = "Directory holding the session transcripts")]
    transcripts: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[clap(about = "Stage one candidate on a session record, before anyone has been asked about it")]
struct SessionStage {
    #[clap(help = "Session id the candidate came from; defaults to the current session")]
    session: Option<String>,

    #[clap(
        long,
        help = "The candidate as YAML: `title`, `key`, `body`, `evidence`, and `classification` \
                and `updates` where they apply. Use '-' to read from stdin."
    )]
    content: Option<String>,

    #[clap(long, help = "Directory holding the session transcripts")]
    transcripts: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[clap(
    about = "Print the staged candidates nobody has been asked about yet, grouped by the key \
             they target; with a session id, that session's entries in full"
)]
struct SessionInbox {
    #[clap(help = "Session id; omit it for every session's staged candidates")]
    session: Option<String>,
}

#[derive(Debug, Args)]
#[clap(
    about = "Record what a distill run did to a session: advance the line it is distilled \
             through, record the documents written, and add to the selection ledger"
)]
struct SessionComplete {
    #[clap(help = "Session id; defaults to the current session")]
    session: Option<String>,

    #[clap(
        long,
        help = "Distill through this line, or through `now` — the transcript's current \
                length. Omit it and the distilled line does not move: that is how an offer the \
                user declined is recorded without a read."
    )]
    lines: Option<String>,

    #[clap(
        long = "wrote",
        help = "Key of a document this run created or updated; repeatable, omit when nothing was kept"
    )]
    wrote: Vec<String>,

    #[clap(
        long,
        help = "How many items were offered to the user without being staged; a staged candidate counts once it is written or rejected"
    )]
    offered: Option<usize>,

    #[clap(
        long = "rejected",
        help = "Title of a proposal the user turned down; repeatable. Rejections are the \
                feedback loop's signal — record them even when nothing was written."
    )]
    rejected: Vec<String>,

    #[clap(
        long = "drop-pending",
        help = "Drop every candidate still staged on this session without counting it as a \
                rejection; pass what the user skipped with --rejected first."
    )]
    drop_pending: bool,

    #[clap(
        long,
        help = "Title for the session record; set once, later calls leave it"
    )]
    title: Option<String>,

    #[clap(
        long,
        help = "One-line summary for the session record; set once, later calls leave it"
    )]
    summary: Option<String>,

    #[clap(long, help = "Directory holding the session transcripts")]
    transcripts: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[clap(
    about = "Mark sessions as seen without reading them: they are distilled through the \
             transcript's end and memory starts from here. No ids means every pending \
             session; the current and any live conversation are always refused."
)]
struct SessionAdopt {
    #[clap(help = "Session ids to adopt; empty means every pending session")]
    sessions: Vec<String>,

    #[clap(long, help = "Directory holding the session transcripts")]
    transcripts: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[clap(about = "Session hooks for agent memory integrations")]
struct ClaudeHook {
    #[command(subcommand)]
    command: HookCommand,
}

#[derive(Debug, Subcommand)]
enum HookCommand {
    SessionStart(HookSessionStart),
    PostTool(HookPostTool),
}

#[derive(Debug, Args)]
#[clap(about = "Print the memory index block for a starting session")]
struct HookSessionStart {}

#[derive(Debug, Args)]
#[clap(about = "Check a document the agent just wrote, and report back what it got wrong")]
struct HookPostTool {}

#[derive(Debug, Args)]
#[clap(about = "Summarize an agent transcript tail into a bounded digest")]
struct ClaudeDigest {
    #[clap(long, help = "Transcript file to read")]
    path: PathBuf,

    #[clap(long, default_value = "0", help = "Skip this many leading lines")]
    from: usize,

    #[clap(long = "max-chars", help = "Character budget for the rendered digest")]
    max_chars: usize,
}

#[derive(Debug, Args)]
#[clap(
    about = help::docs::ABOUT,
    long_about = help::docs::LONG_ABOUT,
    after_help = help::docs::AFTER_HELP
)]
struct Docs {
    #[clap(value_enum, help = "Reference topic to print")]
    topic: Option<DocsTopic>,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum DocsTopic {
    Query,
    Config,
    Schema,
    Agent,
    QuerySchema,
}

#[derive(Debug, Args)]
#[clap(
    about = help::completions::ABOUT,
    long_about = help::completions::LONG_ABOUT,
    after_help = help::completions::AFTER_HELP
)]
struct Completions {
    #[clap(value_enum, help = "Target shell")]
    shell: CompletionShell,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum CompletionShell {
    Bash,
    Elvish,
    Fish,
    Nushell,
    Powershell,
    Zsh,
}

#[derive(Debug, Args)]
#[clap(
    about = help::retrieve::ABOUT,
    long_about = help::retrieve::LONG_ABOUT,
    after_help = help::retrieve::AFTER_HELP
)]
struct Retrieve {
    #[clap(
        long,
        value_name = "N",
        num_args = 0..=1,
        default_missing_value = "1",
        conflicts_with = "depth",
        help = "Expand into child documents to depth N (bare = 1, 0 = unbounded, omitted = not followed)."
    )]
    expand_includes: Option<u64>,

    #[clap(
        long,
        value_name = "N",
        num_args = 0..=1,
        default_missing_value = "1",
        conflicts_with = "context",
        help = "Expand into parent documents to depth N (bare = 1, 0 = unbounded, omitted = not followed)."
    )]
    expand_included_by: Option<u64>,

    #[clap(
        long,
        value_name = "N",
        num_args = 0..=1,
        default_missing_value = "1",
        conflicts_with = "links",
        help = "Expand along outbound reference links to depth N (bare = 1, 0 = unbounded, omitted = not followed)."
    )]
    expand_references: Option<u64>,

    #[clap(
        long,
        value_name = "N",
        num_args = 0..=1,
        default_missing_value = "1",
        help = "Expand along inbound reference links to depth N (bare = 1, 0 = unbounded, omitted = not followed)."
    )]
    expand_referenced_by: Option<u64>,

    #[clap(long, help = "Seed search: BM25 full-text query on title and body.")]
    lexical: Option<String>,

    #[clap(long, help = "Seed search: fuzzy query on title and key.")]
    fuzzy: Option<String>,

    #[clap(long, short = 'd', hide = true)]
    depth: Option<u8>,

    #[clap(long, short = 'c', hide = true)]
    context: Option<u8>,

    #[clap(long, short = 'l', hide = true)]
    links: bool,

    #[clap(
        long,
        short = 'e',
        help = "Exclude document key(s) from results (can be specified multiple times)"
    )]
    exclude: Vec<String>,

    #[clap(
        long,
        short = 'b',
        num_args = 0..=1,
        default_value_t = true,
        default_missing_value = "true",
        help = "Include incoming references (--backlinks false to disable)"
    )]
    backlinks: bool,

    #[clap(long, short = 'f', value_enum, default_value = "markdown")]
    format: RetrieveFormat,

    #[clap(long, help = "Populate the `includes` array with child document edges")]
    children: bool,

    #[clap(
        long,
        num_args = 0..=1,
        default_value_t = true,
        default_missing_value = "true",
        help = "Include each document's frontmatter (--frontmatter false to disable)"
    )]
    frontmatter: bool,

    #[clap(
        long,
        help = "Cap the number of seed documents kept before expansion — top-N by relevance when searching, the first N of the selection otherwise (0 = unlimited)"
    )]
    limit: Option<usize>,

    #[clap(
        long,
        help = "Cap the number of documents returned after expansion, trimming periphery first (0 = unlimited)"
    )]
    max_documents: Option<usize>,

    #[clap(
        long,
        help = "Cap total content tokens across all documents (0 = unlimited)"
    )]
    max_tokens: Option<usize>,

    #[clap(long, help = "Cap content tokens per document (0 = unlimited)")]
    max_document_tokens: Option<usize>,

    #[clap(flatten)]
    selector: FilterArgs,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum RetrieveFormat {
    Markdown,
    Keys,
    Json,
    Yaml,
}

#[derive(Debug, Args)]
struct Search {
    #[clap(long, short = 'p')]
    prompt: String,
}

#[derive(Debug, Args)]
#[clap(
    about = help::find::ABOUT,
    long_about = help::find::LONG_ABOUT,
    after_help = help::find::AFTER_HELP
)]
struct Find {
    #[clap(
        help = "DEPRECATED: bare query defaults to fuzzy; use --fuzzy or --lexical",
        conflicts_with = "fuzzy"
    )]
    pattern: Option<String>,

    #[clap(long, help = "Fuzzy match on document title and key")]
    fuzzy: Option<String>,

    #[clap(long, help = "Lexical (BM25) full-text match on title and body")]
    lexical: Option<String>,

    #[clap(long, short = 'l', help = "Maximum results (0 = unlimited)")]
    limit: Option<usize>,

    #[clap(
        long,
        help = "Cap total content tokens across all results (0 = unlimited)"
    )]
    max_tokens: Option<usize>,

    #[clap(
        long,
        help = "Cap projected `$content` tokens per result (0 = unlimited)"
    )]
    max_document_tokens: Option<usize>,

    #[clap(
        long,
        value_parser = parse_projection_replace,
        help = "Projection: comma-list (name, name=path, name=$selector, $selector) or inline YAML mapping. Replaces the default."
    )]
    project: Option<QueryProjection>,

    #[clap(
        long = "add-fields",
        value_parser = parse_projection_extend,
        conflicts_with = "project",
        help = "Additive projection: same grammar as --project, extends defaults rather than replacing."
    )]
    add_fields: Option<QueryProjection>,

    #[clap(
        long,
        value_name = "PRED",
        help = "Locate blocks: adds a `blocks` field listing each block matching the predicate. PRED is an inline block predicate, e.g. '{ $within: Goals, $text: Q3 }'."
    )]
    blocks: Option<String>,

    #[clap(
        long,
        value_name = "PATTERN",
        help = "Grep over blocks: restricts results to documents whose content matches PATTERN and adds a `matches` field with the matching lines. PATTERN is a Rust regex."
    )]
    matches: Option<String>,

    #[clap(
        long,
        help = "Sort by frontmatter field. Format: field:1 (asc) or field:-1 (desc)."
    )]
    sort: Option<String>,

    #[clap(long, short = 'f', value_enum, default_value = "markdown")]
    format: FindFormat,

    #[clap(flatten)]
    selector: FilterArgs,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum FindFormat {
    Markdown,
    Keys,
    Json,
    Yaml,
}

#[derive(Debug, Args)]
#[clap(
    about = help::count::ABOUT,
    long_about = help::count::LONG_ABOUT,
    after_help = help::count::AFTER_HELP
)]
struct Count {
    #[clap(
        long,
        short = 'l',
        help = "Cap the number of matches counted (0 = unlimited)"
    )]
    limit: Option<usize>,

    #[clap(flatten)]
    selector: FilterArgs,
}

#[derive(Debug, Args)]
#[clap(
    about = help::normalize::ABOUT,
    long_about = help::normalize::LONG_ABOUT,
    after_help = help::normalize::AFTER_HELP
)]
struct Normalize {
    #[clap(
        long = "key",
        short = 'k',
        value_name = "KEY",
        help = "Normalize only this document, leaving its frontmatter as written. Repeatable; omit to rewrite the whole workspace"
    )]
    key: Vec<String>,
}

#[derive(Debug, Args)]
#[clap(
    about = help::init::ABOUT,
    long_about = help::init::LONG_ABOUT,
    after_help = help::init::AFTER_HELP
)]
struct Init {
    #[clap(
        long,
        short = 'y',
        help = "Write the detected configuration without prompting"
    )]
    auto: bool,

    #[clap(
        long,
        help = "Print the proposed configuration and evidence, write nothing"
    )]
    dry_run: bool,

    #[clap(long, help = "Write the static default template without detection")]
    defaults: bool,

    #[clap(long, help = "Print a machine-readable report")]
    json: bool,

    #[clap(
        long,
        help = "Scaffold an Open Knowledge Format v0.2 bundle — conformance schemas, their bindings, and a bundle-root index.md"
    )]
    okf: bool,

    #[clap(
        long,
        alias = "library",
        help = "Subdirectory holding the markdown files"
    )]
    workspace: Option<String>,

    #[clap(long, value_parser = ["wiki", "markdown"], help = "Link format to write")]
    link_format: Option<String>,

    #[clap(long, help = "File extension written inside markdown links")]
    refs_extension: Option<String>,

    #[clap(long, value_parser = ["markdown", "djot"], help = "Source format for the workspace")]
    format: Option<String>,

    #[clap(long, help = "Date format used for keys of date-named documents")]
    date_format: Option<String>,
}

#[derive(Debug, Args)]
#[clap(
    about = help::create::ABOUT,
    long_about = help::create::LONG_ABOUT,
    after_help = help::create::AFTER_HELP
)]
struct Create {
    #[clap(
        help = "Document key. Required in content mode. In template mode, omit it to derive the key from the template's key_template. Subdirectory keys allowed (e.g. people/ada); omit the file extension."
    )]
    key: Option<String>,

    #[clap(
        long,
        short = 'c',
        allow_hyphen_values = true,
        help = "The complete document, frontmatter and title heading included; the body is normalized before writing. Use '-' to read from stdin."
    )]
    content: Option<String>,

    #[clap(
        long,
        short = 't',
        value_name = "NAME",
        help = "Compose the document from the named template in the configuration"
    )]
    template: Option<String>,

    #[clap(
        long,
        value_name = "YAML",
        requires = "template",
        help = "YAML mapping of template variables. Values keep their YAML types: booleans, numbers, lists, nested maps. Requires --template."
    )]
    vars_yaml: Option<String>,

    #[clap(
        long,
        value_name = "JSON",
        conflicts_with = "vars_yaml",
        requires = "template",
        help = "JSON object of template variables. Values keep their JSON types: booleans, numbers, arrays, nested objects. Requires --template."
    )]
    vars_json: Option<String>,

    #[clap(
        long,
        value_name = "NAME=VALUE",
        allow_hyphen_values = true,
        requires = "template",
        help = "Set a single template variable, NAME=VALUE with VALUE used verbatim as a string. Repeatable; always overrides --vars-yaml/--vars-json, wherever it appears. Requires --template."
    )]
    var: Vec<String>,

    #[clap(
        long,
        value_name = "FIELD=VALUE",
        requires = "template",
        help = "Set a single frontmatter field, FIELD=VALUE with VALUE parsed as YAML, written above the rendered document. Repeatable; the last one for a field wins. Requires --template."
    )]
    set: Vec<String>,

    #[clap(
        long,
        short = 'i',
        value_enum,
        help = "Behavior when the document already exists: fail (error), skip (do nothing), and in template mode suffix (append -1, -2, etc.) or override (overwrite). Default: fail, except in template mode without a key, where the derived key gets suffix."
    )]
    if_exists: Option<IfExists>,

    #[clap(
        long,
        help = "Validate the document against the configured schema before writing"
    )]
    strict: bool,

    #[clap(long, short = 'e', help = "Open created file in $EDITOR")]
    edit: bool,
}

#[derive(Debug, Args)]
#[clap(
    about = help::new::ABOUT,
    long_about = help::new::LONG_ABOUT,
    after_help = help::new::AFTER_HELP
)]
struct New {
    #[clap(help = "Title for the new document")]
    title: String,

    #[clap(long, short = 't', help = "Template name from config")]
    template: Option<String>,

    #[clap(long, short = 'c', help = "Content for the new document")]
    content: Option<String>,

    #[clap(
        long,
        short = 'k',
        help = "Explicit document key, bypassing the template's key derivation. Subdirectory keys allowed (e.g. people/ada); omit the file extension. Defaults --if-exists to fail."
    )]
    key: Option<String>,

    #[clap(
        long,
        short = 'i',
        value_enum,
        help = "Behavior when file already exists: suffix (append -1, -2, etc.), override (overwrite), skip (do nothing), fail (error). Default: suffix, or fail when --key is given."
    )]
    if_exists: Option<IfExists>,

    #[clap(long, short = 'e', help = "Open created file in $EDITOR")]
    edit: bool,
}

#[derive(Debug, Args)]
#[clap(
    about = help::tree::ABOUT,
    long_about = help::tree::LONG_ABOUT,
    after_help = help::tree::AFTER_HELP
)]
struct TreeArgs {
    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        help = "Output format: markdown (nested list with links), keys, json, yaml"
    )]
    format: TreeFormat,

    #[clap(
        long,
        short = 'd',
        default_value = "4",
        help = "Maximum depth to traverse"
    )]
    depth: u8,

    #[clap(
        long,
        value_parser = parse_projection_replace,
        help = "Projection: comma-list (name, name=path, name=$selector, $selector) or inline YAML mapping. Replaces user-frontmatter additions."
    )]
    project: Option<QueryProjection>,

    #[clap(
        long = "add-fields",
        value_parser = parse_projection_extend,
        conflicts_with = "project",
        help = "Additive projection: extends each tree node's default fields. Same grammar as --project."
    )]
    add_fields: Option<QueryProjection>,

    #[clap(flatten)]
    selector: FilterArgs,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum TreeFormat {
    Markdown,
    Keys,
    Json,
    Yaml,
}

#[derive(Debug, Args)]
#[clap(
    about = help::schema::ABOUT,
    long_about = help::schema::LONG_ABOUT,
    after_help = help::schema::AFTER_HELP
)]
struct Schema {
    #[command(subcommand)]
    command: Option<SchemaCommand>,

    #[clap(flatten)]
    fields: SchemaFields,
}

#[derive(Debug, Subcommand)]
enum SchemaCommand {
    Validate(SchemaValidate),
}

#[derive(Debug, Args)]
struct SchemaFields {
    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        help = "Output format for schema"
    )]
    format: SchemaFormat,

    #[clap(long, help = "Restrict output to a specific field (and its children)")]
    field: Option<String>,

    #[clap(flatten)]
    selector: FilterArgs,
}

#[derive(Debug, Args)]
#[clap(about = "Validate documents against their configured schemas")]
struct SchemaValidate {
    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "text",
        help = "Output format for validation reports"
    )]
    format: ValidateFormat,

    #[clap(
        long = "schema-file",
        help = "Validate the selected documents against this schema file directly, bypassing the [schemas] config bindings"
    )]
    schema_file: Option<PathBuf>,

    #[clap(
        long,
        help = "Print the binding trace (which section/block bound to which schema entry) instead of validating"
    )]
    explain: bool,

    #[clap(flatten)]
    selector: FilterArgs,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum SchemaFormat {
    Markdown,
    Json,
    Yaml,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum ValidateFormat {
    Text,
    Json,
}

#[derive(Debug, Args)]
#[clap(
    about = help::stats::ABOUT,
    long_about = help::stats::LONG_ABOUT,
    after_help = help::stats::AFTER_HELP
)]
struct Stats {
    #[command(subcommand)]
    command: Option<StatsCommand>,

    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        help = "Output format for statistics"
    )]
    format: StatsFormat,

    #[clap(
        long,
        short = 'k',
        help = "Document key for per-document stats. Omit for aggregate graph statistics."
    )]
    key: Option<String>,
}

#[derive(Debug, Subcommand)]
enum StatsCommand {
    #[clap(
        about = "List pages with near-identical, mutually-similar counterparts across the store"
    )]
    Similarity {
        #[clap(
            long,
            short = 't',
            default_value_t = DEFAULT_SIMILARITY_THRESHOLD,
            value_parser = parse_similarity_threshold,
            help = "Match level a pair must clear in both directions. Lower reports looser matches, higher only closer ones."
        )]
        threshold: f32,
    },
}

fn parse_similarity_threshold(value: &str) -> Result<f32, String> {
    let threshold: f32 = value
        .parse()
        .map_err(|_| format!("'{}' is not a number", value))?;
    if !threshold.is_finite() || threshold <= 0.0 {
        return Err("threshold must be a positive number (typically between 0.5 and 1.0)".into());
    }
    Ok(threshold)
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum StatsFormat {
    Markdown,
    Csv,
    Json,
    Yaml,
}

#[derive(Debug, Args)]
#[clap(
    about = help::export::ABOUT,
    long_about = help::export::LONG_ABOUT,
    after_help = help::export::AFTER_HELP
)]
struct Export {
    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "dot",
        help = "Output format"
    )]
    format: Format,
    #[clap(
        long,
        short = 'd',
        global = true,
        required = false,
        default_value = "0"
    )]
    depth: u8,
    #[clap(
        long,
        global = true,
        required = false,
        default_value = "false",
        help = "Include section headers and create subgraphs for detailed visualization. When enabled, shows document structure with sections grouped in colored subgraphs"
    )]
    include_headers: bool,

    #[clap(flatten)]
    selector: FilterArgs,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum Format {
    Dot,
}

#[derive(Debug, Clone, clap::ValueEnum, PartialEq, Eq)]
enum MutationFormat {
    Markdown,
    Keys,
}

#[derive(Debug, Args)]
#[clap(
    about = help::squash::ABOUT,
    long_about = help::squash::LONG_ABOUT,
    after_help = help::squash::AFTER_HELP
)]
struct Squash {
    #[clap(help = "Document key to squash")]
    key: String,
    #[clap(long, short, global = true, required = false, default_value = "2")]
    depth: u8,
}

#[derive(Debug, Args)]
struct GlobalOpts {
    #[clap(long, short, global = true, required = false, default_value = "0")]
    verbose: u8,
}

#[derive(Debug, Args)]
#[clap(
    about = help::rename::ABOUT,
    long_about = help::rename::LONG_ABOUT,
    after_help = help::rename::AFTER_HELP
)]
struct Rename {
    #[clap(help = "Current document key")]
    old_key: String,

    #[clap(help = "New document key")]
    new_key: String,

    #[clap(long, help = "Preview changes without writing to disk")]
    dry_run: bool,

    #[clap(long, help = "Suppress progress output")]
    quiet: bool,

    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        help = "Output format. `keys` prints affected document keys (one per line) and suppresses progress."
    )]
    format: MutationFormat,

    #[clap(long = "keys", hide = true)]
    keys_legacy: bool,
}

#[derive(Debug, Args)]
#[clap(
    about = help::delete::ABOUT,
    long_about = help::delete::LONG_ABOUT,
    after_help = help::delete::AFTER_HELP
)]
struct Delete {
    #[clap(help = "Document key to delete (sugar for --filter '$key: K')")]
    key: Option<String>,

    #[clap(
        short = 'k',
        long = "key",
        value_name = "KEY",
        conflicts_with = "key",
        help = "Document key to delete; same as the positional KEY (matches retrieve/update)"
    )]
    key_flag: Option<String>,

    #[clap(
        long,
        help = "Filter expression (inline YAML). Required if positional KEY omitted."
    )]
    filter: Option<String>,

    #[clap(
        long,
        value_name = "ARG",
        help = "Document-level expect guard: assert the number of matched documents. ARG is N or '{ min: M, max: N }'."
    )]
    expect: Option<String>,

    #[clap(
        long,
        help = "Require the document-level --expect guard. Aborts before deleting if it is missing, or if a document rewritten by link cleanup would fail its bound schema. --dry-run is exempt from the guard requirement only."
    )]
    strict: bool,

    #[clap(long, help = "Preview changes without writing to disk")]
    dry_run: bool,

    #[clap(long, help = "Suppress progress output")]
    quiet: bool,

    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        help = "Output format. `keys` prints affected document keys (one per line) and suppresses progress."
    )]
    format: MutationFormat,

    #[clap(long = "keys", hide = true)]
    keys_legacy: bool,
}

#[derive(Debug, Args)]
#[clap(
    about = help::extract::ABOUT,
    long_about = help::extract::LONG_ABOUT,
    after_help = help::extract::AFTER_HELP
)]
struct Extract {
    #[clap(
        help = "Document key containing the section to extract",
        required_unless_present = "key_flag"
    )]
    key: Option<String>,

    #[clap(
        short = 'k',
        long = "key",
        value_name = "KEY",
        conflicts_with = "key",
        help = "Document key containing the section to extract; same as the positional KEY"
    )]
    key_flag: Option<String>,

    #[clap(
        long,
        value_name = "KEY",
        conflicts_with = "list",
        help = "Key for the extracted document, bypassing the action's key_template. Fails if the document already exists."
    )]
    new_key: Option<String>,

    #[clap(
        long,
        help = "Section title to extract (case-insensitive)",
        conflicts_with = "block"
    )]
    section: Option<String>,

    #[clap(
        long,
        help = "Block number to extract (1-indexed)",
        conflicts_with = "section"
    )]
    block: Option<usize>,

    #[clap(long, help = "List all sections with block numbers")]
    list: bool,

    #[clap(long, help = "Action name from config to use for extraction")]
    action: Option<String>,

    #[clap(long, help = "Preview changes without writing to disk")]
    dry_run: bool,

    #[clap(long, help = "Suppress progress output")]
    quiet: bool,

    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        help = "Output format. `keys` prints affected document keys (one per line) and suppresses progress."
    )]
    format: MutationFormat,

    #[clap(long = "keys", hide = true)]
    keys_legacy: bool,
}

#[derive(Debug, Args)]
#[clap(
    about = help::update::ABOUT,
    long_about = help::update::LONG_ABOUT,
    after_help = help::update::AFTER_HELP
)]
struct Update {
    #[clap(
        long,
        short = 'k',
        help = "Match by document key. Repeatable: 1 key uses $eq, 2+ uses $in. Body-overwrite mode requires exactly one."
    )]
    key: Vec<String>,

    #[clap(
        long,
        short = 'c',
        allow_hyphen_values = true,
        help = "New full markdown content (body-overwrite mode). Use '-' to read from stdin."
    )]
    content: Option<String>,

    #[clap(
        long,
        help = "Filter expression for frontmatter mutation mode (inline YAML). Combined with -k via AND."
    )]
    filter: Option<String>,

    #[clap(
        long,
        help = "Frontmatter $set assignment FIELD=VALUE. VALUE is parsed as a YAML scalar."
    )]
    set: Vec<String>,

    #[clap(long, help = "Frontmatter $unset field name.")]
    unset: Vec<String>,

    #[clap(
        long = "replace",
        value_name = "ARG",
        help = "$replace: replace each selected block. ARG is '{ <selector>, content: <markdown> }'."
    )]
    replace: Option<String>,

    #[clap(
        long = "replace-text",
        value_name = "ARG",
        help = "$replaceText: rewrite own text of each selected block. ARG is '{ <selector>, from: X, to: Y }'; omit 'from' and 'to' replaces the entire own text."
    )]
    replace_text: Option<String>,

    #[clap(
        long = "insert-before",
        value_name = "ARG",
        help = "$insertBefore: insert sibling content before each selected block. ARG is '{ <selector>, content: <markdown> }'."
    )]
    insert_before: Option<String>,

    #[clap(
        long = "insert-after",
        value_name = "ARG",
        help = "$insertAfter: insert sibling content after each selected block. ARG is '{ <selector>, content: <markdown> }'."
    )]
    insert_after: Option<String>,

    #[clap(
        long = "append",
        value_name = "ARG",
        help = "$append: append child content to each selected container. ARG is '{ <selector>, content: <markdown> }'."
    )]
    append: Option<String>,

    #[clap(
        long = "delete",
        value_name = "ARG",
        help = "$delete: remove each selected block. ARG is the '{ <selector> }' mapping ('{}' selects every block)."
    )]
    delete: Option<String>,

    #[clap(
        long,
        value_name = "ARG",
        help = "Document-level expect guard: assert the number of matched documents. ARG is N or '{ min: M, max: N }'."
    )]
    expect: Option<String>,

    #[clap(
        long,
        help = "Require an expect guard on every mutating application (document-level --expect and each block operator's expect). Aborts before writing if any is missing, or if a written document would fail its bound schema. --dry-run is exempt from the guard requirement only."
    )]
    strict: bool,

    #[clap(long, help = "Preview without writing")]
    dry_run: bool,

    #[clap(long, help = "Suppress progress output")]
    quiet: bool,
}

#[derive(Debug, Args)]
#[clap(
    about = help::attach::ABOUT,
    long_about = help::attach::LONG_ABOUT,
    after_help = help::attach::AFTER_HELP
)]
struct Attach {
    #[clap(
        long,
        help = "Configured attach action(s) to attach to. Repeatable for multiple targets."
    )]
    to: Vec<String>,

    #[clap(long, short = 'k', help = "Source document key to attach")]
    key: Option<String>,

    #[clap(long, help = "List configured attach actions")]
    list: bool,

    #[clap(long, help = "Preview without writing")]
    dry_run: bool,

    #[clap(long, help = "Suppress progress output")]
    quiet: bool,
}

#[derive(Debug, Args)]
#[clap(
    about = help::inline::ABOUT,
    long_about = help::inline::LONG_ABOUT,
    after_help = help::inline::AFTER_HELP
)]
struct Inline {
    #[clap(
        help = "Document key containing the reference to inline",
        required_unless_present = "key_flag"
    )]
    key: Option<String>,

    #[clap(
        short = 'k',
        long = "key",
        value_name = "KEY",
        conflicts_with = "key",
        help = "Document key containing the reference to inline; same as the positional KEY"
    )]
    key_flag: Option<String>,

    #[clap(long, help = "Reference key or title to inline")]
    reference: Option<String>,

    #[clap(long, help = "Block number to inline (1-indexed)")]
    block: Option<usize>,

    #[clap(long, help = "List all block references with numbers")]
    list: bool,

    #[clap(long, help = "Action name from config to use for inlining")]
    action: Option<String>,

    #[clap(long, help = "Inline as blockquote instead of section")]
    as_quote: bool,

    #[clap(long, help = "Keep the target document after inlining")]
    keep_target: bool,

    #[clap(long, help = "Preview changes without writing to disk")]
    dry_run: bool,

    #[clap(long, help = "Suppress progress output")]
    quiet: bool,

    #[clap(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        help = "Output format. `keys` prints affected document keys (one per line) and suppresses progress."
    )]
    format: MutationFormat,

    #[clap(long = "keys", hide = true)]
    keys_legacy: bool,
}

fn main() {
    debug!("parsing arguments");
    let app = App::parse();

    if app.global_opts.verbose > 1 {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_writer(std::io::stderr)
            .init();
    } else if app.global_opts.verbose > 0 {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_writer(std::io::stderr)
            .init();
    }

    debug!("starting command processing");
    match app.command {
        Command::Normalize(normalize) => {
            normalize_command(normalize);
        }
        Command::Tree(tree) => {
            tree_command(tree);
        }
        Command::Squash(squash) => {
            squash_command(squash);
        }
        Command::Init(init) => init_command(init),
        Command::Create(create) => create_command(create),
        Command::New(new) => new_command(new),
        Command::Retrieve(retrieve) => retrieve_command(retrieve),
        Command::Find(find) => find_command(find),
        Command::Count(count) => count_command(count),
        Command::Export(export) => export_command(export),
        Command::Schema(schema) => schema_command(schema),
        Command::Stats(stats) => stats_command(stats),
        Command::Rename(rename) => rename_command(rename),
        Command::Delete(delete) => delete_command(delete),
        Command::Extract(extract) => extract_command(extract),
        Command::Inline(inline) => inline_command(inline),
        Command::Update(update) => update_command(update),
        Command::Attach(attach) => attach_command(attach),
        Command::Completions(completions) => completions_command(completions),
        Command::Docs(docs) => docs_command(docs),
        Command::Internal(internal) => internal_command(internal),
    }
}

fn internal_command(args: Internal) {
    match args.command {
        InternalCommand::Claude(claude) => internal_claude_command(claude),
    }
}

fn internal_claude_command(args: InternalClaude) {
    match args.command {
        ClaudeCommand::Digest(digest) => claude_digest_command(digest),
        ClaudeCommand::Enable(enable) => {
            let code = enable_memory(&EnableOptions {
                typed: enable.typed,
                queries: enable.queries,
                body: enable.body,
                config: enable.config,
                schemas: enable.schemas,
                knobs: enable.knobs,
                root: enable.root,
            });
            if code != 0 {
                std::process::exit(code);
            }
        }
        ClaudeCommand::Hook(hook) => claude_hook_command(hook),
        ClaudeCommand::Session(session) => claude_session_command(session),
        ClaudeCommand::Policy(_) => {
            let Some(store) = enter_memory_store(None) else {
                eprintln!("error: this directory is not a memory-enabled iwe workspace");
                eprintln!("hint: run `iwe internal claude enable` (or /iwe:init) first");
                std::process::exit(1);
            };
            let (report, ok) = policy_report(&store);
            print!("{report}");
            if !ok {
                std::process::exit(1);
            }
        }
        ClaudeCommand::Prompt(prompt) => match prompt_body(prompt.name.as_str()) {
            Some(body) => print!("{body}"),
            None => {
                eprintln!("error: no prompt named {}", prompt.name.as_str());
                std::process::exit(1);
            }
        },
    }
}

fn claude_session_command(args: ClaudeSession) {
    let Some(store) = enter_memory_store(None) else {
        eprintln!("error: this directory is not a memory-enabled iwe workspace");
        eprintln!("hint: run `iwe internal claude enable` (or /iwe:init) first");
        std::process::exit(1);
    };

    let report = match args.command {
        SessionCommand::Brief(_) => {
            let mut app = App::command();
            app.build();
            print!("{}", session_brief(&store, &app));
            return;
        }
        SessionCommand::List(list) => session_list(
            &SessionOptions {
                transcripts: list.transcripts,
                current: None,
            },
            list.all,
        ),
        SessionCommand::Read(read) => session_read(
            &store,
            &SessionOptions {
                transcripts: read.transcripts,
                current: None,
            },
            read.session.as_deref(),
            read.from,
            read.max_chars,
        ),
        SessionCommand::Stage(stage) => session_stage(
            &store,
            &SessionOptions {
                transcripts: stage.transcripts,
                current: None,
            },
            &StageOptions {
                session: stage.session,
                content: match stage.content.as_deref() {
                    Some("-") => read_stdin(),
                    None => read_stdin_if_available(),
                    Some(inline) => inline.to_string(),
                },
            },
        ),
        SessionCommand::Inbox(inbox) => session_inbox(inbox.session.as_deref()),
        SessionCommand::Complete(complete) => session_complete(
            &store,
            &SessionOptions {
                transcripts: complete.transcripts,
                current: None,
            },
            &CompleteOptions {
                session: complete.session,
                lines: complete.lines,
                wrote: complete.wrote,
                offered: complete.offered,
                rejected: complete.rejected,
                drop_pending: complete.drop_pending,
                title: complete.title,
                summary: complete.summary,
            },
        ),
        SessionCommand::Adopt(adopt) => session_adopt(
            &SessionOptions {
                transcripts: adopt.transcripts,
                current: None,
            },
            &adopt.sessions,
        ),
    };

    match report {
        Ok(report) => print!("{}", report),
        Err(error) => {
            eprintln!("error: {}", error);
            std::process::exit(1);
        }
    }
}

fn claude_hook_command(args: ClaudeHook) {
    let payload = read_hook_payload();

    let output = match args.command {
        HookCommand::SessionStart(_) => enter_memory_store(payload.text("cwd"))
            .and_then(|store| render_memory_index(&store, payload.text("session_id"))),
        HookCommand::PostTool(_) => post_tool_report(&payload).map(|report| {
            let body = serde_json::json!({
                "suppressOutput": true,
                "systemMessage": report.notice,
                "hookSpecificOutput": {
                    "hookEventName": "PostToolUse",
                    "additionalContext": report.context,
                },
            });
            format!("{}\n", body)
        }),
    };

    if let Some(output) = output {
        print!("{}", output);
    }
}

fn claude_digest_command(args: ClaudeDigest) {
    let result = digest_claude_transcript(&args.path, args.from, args.max_chars);

    let digest = match result {
        Ok(digest) => digest,
        Err(error) => {
            eprintln!("error: {}: {}", args.path.display(), error);
            std::process::exit(1);
        }
    };

    let written = writeln!(std::io::stdout(), "{}\n{}", digest.covered, digest.text);
    if let Err(error) = written
        && error.kind() != std::io::ErrorKind::BrokenPipe
    {
        eprintln!("error: {}", error);
        std::process::exit(1);
    }
}

fn docs_command(args: Docs) {
    match args.topic {
        Some(DocsTopic::Query) => print!("{}", help::docs::QUERY),
        Some(DocsTopic::Config) => print!("{}", help::docs::CONFIG),
        Some(DocsTopic::Schema) => print!("{}", help::docs::SCHEMA),
        Some(DocsTopic::Agent) => print!("{}", help::docs::AGENT),
        Some(DocsTopic::QuerySchema) => print!("{}", current_query_schema()),
        None => print!("{}", help::docs::INDEX),
    }
}

fn visible_command_tree() -> clap::Command {
    let full = App::command();
    let visible: Vec<clap::Command> = full
        .get_subcommands()
        .filter(|subcommand| !subcommand.is_hide_set())
        .cloned()
        .collect();

    let mut tree = clap::Command::new(BIN_NAME)
        .bin_name(BIN_NAME)
        .version(env!("CARGO_PKG_VERSION"))
        .args(full.get_arguments().cloned().collect::<Vec<_>>())
        .subcommands(visible);

    if let Some(about) = full.get_about() {
        tree = tree.about(about.clone());
    }
    if let Some(after_help) = full.get_after_help() {
        tree = tree.after_help(after_help.clone());
    }

    tree
}

fn completions_command(args: Completions) {
    let mut cmd = visible_command_tree();
    let bin_name = cmd.get_name().to_string();
    let mut out = std::io::stdout();
    match args.shell {
        CompletionShell::Bash => generate(clap_complete::Shell::Bash, &mut cmd, bin_name, &mut out),
        CompletionShell::Elvish => {
            generate(clap_complete::Shell::Elvish, &mut cmd, bin_name, &mut out)
        }
        CompletionShell::Fish => generate(clap_complete::Shell::Fish, &mut cmd, bin_name, &mut out),
        CompletionShell::Powershell => generate(
            clap_complete::Shell::PowerShell,
            &mut cmd,
            bin_name,
            &mut out,
        ),
        CompletionShell::Zsh => generate(clap_complete::Shell::Zsh, &mut cmd, bin_name, &mut out),
        CompletionShell::Nushell => generate(Nushell, &mut cmd, bin_name, &mut out),
    }
}

fn print_truncation_warning(noun: &str, count_knob: &str, truncation: &Truncation) {
    if !truncation.is_truncated() {
        return;
    }
    let mut msg = format!(
        "warning: output truncated — returned {}/{} {}",
        truncation.emitted, truncation.matched, noun
    );
    if !truncation.clipped.is_empty() {
        msg.push_str(&format!(
            ", {} clipped to --max-document-tokens",
            truncation.clipped.len()
        ));
    }
    match truncation.budget {
        Some(budget) => msg.push_str(&format!(
            "; ~{} tokens (budget {})",
            truncation.tokens, budget
        )),
        None => msg.push_str(&format!("; ~{} tokens", truncation.tokens)),
    }
    let mut knobs: Vec<&str> = Vec::new();
    if truncation.emitted < truncation.matched {
        knobs.push(count_knob);
    }
    if truncation.budget.is_some() {
        knobs.push("--max-tokens");
    }
    if !truncation.clipped.is_empty() {
        knobs.push("--max-document-tokens");
    }
    msg.push_str(". Narrow with --filter");
    if !knobs.is_empty() {
        msg.push_str(&format!(" or raise {}", knobs.join("/")));
    }
    msg.push('.');
    eprintln!("{}", msg);
}

#[derive(Debug, Clone, Default)]
struct Expansion {
    includes: u32,
    included_by: u32,
    references: u32,
    referenced_by: u32,
}

fn expand_direction(new: Option<u64>, legacy: Option<u32>) -> u32 {
    match new {
        Some(n) => diwe::retrieve::expand_depth(n),
        None => legacy.unwrap_or(0),
    }
}

fn resolve_expansion(args: &Retrieve) -> Expansion {
    Expansion {
        includes: expand_direction(args.expand_includes, args.depth.map(u32::from)),
        included_by: expand_direction(args.expand_included_by, args.context.map(u32::from)),
        references: expand_direction(args.expand_references, args.links.then_some(1)),
        referenced_by: args
            .expand_referenced_by
            .map(diwe::retrieve::expand_depth)
            .unwrap_or(0),
    }
}

#[tracing::instrument(level = "debug")]
fn retrieve_command(args: Retrieve) {
    let config = get_configuration();
    let searching = args.lexical.is_some() || args.fuzzy.is_some();

    let (graph, index) = if searching {
        let (g, i) = load_search_graph(&config);
        (g, Some(i))
    } else {
        (load_graph(&config), None)
    };

    let expansion = resolve_expansion(&args);
    let exclude: std::collections::HashSet<Key> = args
        .exclude
        .iter()
        .map(|s| graph.resolve_existing_key(s))
        .collect();
    let mut options = RetrieveOptions {
        includes: expansion.includes,
        included_by: expansion.included_by,
        references: expansion.references,
        referenced_by: expansion.referenced_by,
        backlinks: args.backlinks,
        exclude,
        children: args.children,
        frontmatter: args.frontmatter,
        filter: None,
        limit: args.limit,
        max_documents: args.max_documents,
        max_tokens: args.max_tokens,
        max_document_tokens: args.max_document_tokens,
    };

    let reader = DocumentReader::new(&graph);

    let output = if searching {
        let candidate_filter = resolve_filter(&args.selector, &graph);
        let candidates: Vec<Key> = match &candidate_filter {
            None => graph.keys(),
            Some(f) => liwe::query::evaluate(f, &graph),
        };
        let index = index.as_ref().expect("search graph carries an index");
        if let Some(q) = args.lexical.as_deref()
            && !index.has_query_terms(q)
        {
            eprintln!(
                "warning: --lexical query '{}' has no searchable terms after stop-word removal and stemming; it matches nothing. Try --fuzzy for common or partial words.",
                q
            );
        }
        let spec = liwe::query::SearchSpec::new(args.lexical.clone(), args.fuzzy.clone());
        let seeds = diwe::search_query::ranked(&graph, index, &candidates, &spec);
        reader.retrieve_many(&seeds, &options)
    } else {
        let explicit_keys = args.selector.key.clone();
        let other_selectors_present = args.selector.has_non_key_clauses();

        let key_strings: Vec<String> = if explicit_keys.is_empty() {
            let stdin_content = read_stdin_if_available();
            let keys: Vec<String> = stdin_content
                .lines()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if keys.is_empty() && !other_selectors_present {
                eprintln!(
                    "Error: No document key provided. Use -k <key>, --filter, --lexical, or pipe keys via stdin."
                );
                std::process::exit(1);
            }
            keys
        } else {
            explicit_keys
        };

        let keys: Vec<Key> = key_strings
            .iter()
            .map(|k| graph.resolve_existing_key(k))
            .collect();
        exit_on_missing_documents(&graph, &keys);

        options.filter = resolve_filter(&args.selector, &graph);
        reader.retrieve_many(&keys, &options)
    };

    match args.format {
        RetrieveFormat::Json => {
            let json = serde_json::to_string_pretty(&output.documents)
                .expect("Failed to serialize to JSON");
            println!("{}", json);
        }
        RetrieveFormat::Yaml => {
            let yaml =
                serde_yaml::to_string(&output.documents).expect("Failed to serialize to YAML");
            print!("{}", yaml);
        }
        RetrieveFormat::Keys => {
            for doc in &output.documents {
                println!("{}", doc.key);
            }
        }
        RetrieveFormat::Markdown => {
            let md_options = graph.format_options().markdown_options();
            let renderer =
                RetrieveRenderer::new(&output, &md_options, &graph, args.max_document_tokens);
            print!("{}", renderer.render());
        }
    }

    print_truncation_warning("documents", "--max-documents", &output.truncation);
}

#[tracing::instrument(level = "debug")]
fn lower_block_flags(args: &Find) -> Result<(Vec<ProjectionField>, Option<Filter>), String> {
    let mut fields: Vec<ProjectionField> = Vec::new();
    let mut filter: Option<Filter> = None;

    if let Some(arg) = &args.blocks {
        let value: serde_yaml::Value =
            serde_yaml::from_str(arg).map_err(|e| format!("invalid --blocks predicate: {}", e))?;
        let pred = parse_block_predicate(&value, "$blocks")
            .map_err(|e| format!("invalid --blocks predicate: {}", e))?;
        fields.push(ProjectionField {
            output: "blocks".to_string(),
            source: ProjectionSource::Blocks(pred),
        });
    }

    if let Some(pattern) = &args.matches {
        let regex = BlockRegex::compile(pattern)
            .map_err(|e| format!("invalid --matches pattern: {}", e))?;
        fields.push(ProjectionField {
            output: "matches".to_string(),
            source: ProjectionSource::Matches(MatchesSource {
                pattern: regex.clone(),
                scope: BlockPredicate::empty(),
            }),
        });
        filter = Some(Filter::Content(BlockPredicate(vec![BlockOp::Matches(
            regex,
        )])));
    }

    Ok((fields, filter))
}

fn find_command(args: Find) {
    let config = get_configuration();
    let (graph, index) = load_search_graph(&config);

    let sort = args
        .sort
        .as_deref()
        .map(parse_sort_arg)
        .transpose()
        .unwrap_or_else(|e| {
            eprintln!("error: {}", e);
            std::process::exit(2);
        });
    let (extra_fields, matches_filter) = lower_block_flags(&args).unwrap_or_else(|e| {
        eprintln!("error: {}", e);
        std::process::exit(2);
    });
    let base_project = args.project.clone().or_else(|| args.add_fields.clone());
    let project = match base_project {
        Some(mut p) => {
            p.fields.extend(extra_fields);
            Some(p)
        }
        None if !extra_fields.is_empty() => Some(QueryProjection::extend(extra_fields)),
        None => None,
    };

    let fuzzy = match args.pattern {
        Some(p) => {
            eprintln!(
                "warning: the bare `find <query>` form is deprecated and defaults to fuzzy \
                 matching; it will be removed. Use `find --fuzzy <query>` or `find --lexical <query>`."
            );
            Some(p)
        }
        None => args.fuzzy,
    };

    let filter = match (resolve_filter(&args.selector, &graph), matches_filter) {
        (Some(f), Some(mf)) => Some(Filter::And(vec![f, mf])),
        (Some(f), None) => Some(f),
        (None, Some(mf)) => Some(mf),
        (None, None) => None,
    };

    let finder = DocumentFinder::with_index(&graph, &index);
    let options = FindOptions {
        fuzzy,
        lexical: args.lexical,
        refs_to: None,
        refs_from: None,
        filter,
        limit: args.limit,
        sort,
        project: project.clone(),
        max_tokens: args.max_tokens,
        max_document_tokens: args.max_document_tokens,
    };

    let output = finder.find(&options);

    if let Some(q) = options.lexical.as_deref()
        && !index.has_query_terms(q)
    {
        eprintln!(
            "warning: --lexical query '{}' has no searchable terms after stop-word removal and stemming; it matches nothing. Try --fuzzy for common or partial words.",
            q
        );
    }

    match args.format {
        FindFormat::Json => {
            let json =
                serde_json::to_string_pretty(&output.results).expect("Failed to serialize to JSON");
            println!("{}", json);
        }
        FindFormat::Yaml => {
            let yaml = serde_yaml::to_string(&output.results).expect("Failed to serialize to YAML");
            print!("{}", yaml);
        }
        FindFormat::Keys => {
            for key in &output.keys {
                println!("{}", key);
            }
        }
        FindFormat::Markdown => {
            let content_output_names: Vec<String> = match &project {
                Some(p) => p
                    .fields
                    .iter()
                    .filter(|f| f.source.is_content_shaped())
                    .map(|f| f.output.clone())
                    .collect(),
                None => Vec::new(),
            };
            let narrowed_content = project
                .as_ref()
                .map(|p| {
                    p.fields
                        .iter()
                        .any(|f| matches!(&f.source, ProjectionSource::ContentBlocks(_)))
                })
                .unwrap_or(false);
            let grep_output_names: Vec<String> = match &project {
                Some(p) => p
                    .fields
                    .iter()
                    .filter(|f| f.source.is_block_lines())
                    .map(|f| f.output.clone())
                    .collect(),
                None => Vec::new(),
            };
            let md_options = graph.format_options().markdown_options();
            let renderer = FindBlockRenderer::new(
                &md_options,
                &graph,
                args.max_document_tokens,
                &output.truncation.clipped,
            );
            print!(
                "{}",
                renderer.render(
                    &output.keys,
                    &output.results,
                    &content_output_names,
                    narrowed_content,
                    &grep_output_names
                )
            );
        }
    }

    print_truncation_warning("documents", "--limit", &output.truncation);
}

#[tracing::instrument(level = "debug")]
fn count_command(args: Count) {
    use liwe::query::{CountOp, Operation, Outcome, execute};

    let config = get_configuration();
    let graph = load_graph(&config);

    let mut op = CountOp::new();
    if let Some(f) = resolve_filter(&args.selector, &graph) {
        op = op.filter(f);
    }
    if let Some(n) = args.limit
        && n > 0
    {
        op = op.limit(n as u64);
    }

    match execute(&Operation::Count(op), &graph).expect("count query does not fail") {
        Outcome::Count(n) => println!("{}", n),
        _ => unreachable!(),
    }
}

#[tracing::instrument(level = "debug")]
fn init_command(init: Init) {
    info!("initializing IWE");

    let options = InitOptions {
        auto: init.auto,
        dry_run: init.dry_run,
        use_defaults: init.defaults,
        json: init.json,
        okf: init.okf,
        overrides: Overrides {
            workspace: init.workspace,
            link_format: init.link_format,
            refs_extension: init.refs_extension,
            format: init.format,
            date_format: init.date_format,
        },
    };

    let code = init_workspace(&current_root(), &options);
    if code != 0 {
        std::process::exit(code);
    }
}

#[tracing::instrument(level = "debug")]
fn new_command(args: New) {
    let config = get_configuration();
    let workspace_path = get_workspace_path(&config);

    let content = args.content.unwrap_or_else(read_stdin_if_available);

    let if_exists = args.if_exists.unwrap_or(if args.key.is_some() {
        IfExists::Fail
    } else {
        IfExists::Suffix
    });

    let mut variables = Variables::new();
    variables.insert(
        TITLE_VARIABLE.to_string(),
        serde_yaml::Value::String(args.title),
    );
    variables.insert(
        BODY_VARIABLE.to_string(),
        serde_yaml::Value::String(content),
    );

    let creator = DocumentCreator::new(&config, workspace_path);
    let options = CreateOptions {
        template_name: args.template,
        variables,
        key: args.key,
        if_exists,
        frontmatter: None,
        empty_key_error: "Generated key is empty. Give the document a title, or pass --key."
            .to_string(),
    };

    match creator.prepare(options) {
        Ok(Some(prepared)) => match creator.write_document(&prepared) {
            Ok(None) => {}
            Ok(Some(doc)) => {
                println!("{}", doc.path.display());

                if args.edit {
                    open_in_editor(&doc.path);
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        },
        Ok(None) => {}
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

#[tracing::instrument(level = "debug")]
fn create_command(args: Create) {
    if args.template.is_some() && args.content.is_some() {
        eprintln!(
            "error: --content and --template are mutually exclusive: content mode writes the \
             document you pass, template mode composes it from a named template"
        );
        std::process::exit(1);
    }

    let config = get_configuration();
    let workspace_path = get_workspace_path(&config);
    let creator = DocumentCreator::new(&config, workspace_path);

    let prepared = if args.template.is_some() {
        prepare_from_template(&args, &creator)
    } else {
        prepare_from_content(&args, &creator)
    };

    let mut prepared = match prepared {
        Ok(Some(prepared)) => prepared,
        Ok(None) => return,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    prepared.content = normalize_content(&config, &prepared.key, &prepared.content);

    if args.strict {
        gate_pending(&config, &[(prepared.key.clone(), prepared.content.clone())]);
    }

    match creator.write_document(&prepared) {
        Ok(None) => {}
        Ok(Some(doc)) => {
            println!("{}", doc.path.display());

            if args.edit {
                open_in_editor(&doc.path);
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn prepare_from_content(
    args: &Create,
    creator: &DocumentCreator,
) -> Result<Option<PreparedDocument>, String> {
    let key = args.key.clone().unwrap_or_else(|| {
        eprintln!(
            "error: content mode needs an explicit key: iwe create <key> --content '<document>'"
        );
        std::process::exit(1);
    });

    let if_exists = match args.if_exists.clone().unwrap_or(IfExists::Fail) {
        IfExists::Suffix => {
            eprintln!(
                "error: --if-exists suffix is template-mode only; an explicit key is the \
                 document's identity, so pick fail or skip"
            );
            std::process::exit(1);
        }
        IfExists::Override => {
            eprintln!(
                "error: --if-exists override is not available in content mode; use `iwe update` \
                 to replace an existing document"
            );
            std::process::exit(1);
        }
        if_exists => if_exists,
    };

    let content = match args.content.as_deref() {
        Some("-") => read_stdin(),
        None => read_stdin_if_available(),
        Some(inline) => inline.to_string(),
    };
    if content.trim().is_empty() {
        eprintln!(
            "error: content mode needs a document: pass --content '<document>' or pipe it on stdin"
        );
        std::process::exit(1);
    }

    creator.prepare_content(ContentOptions {
        key,
        content,
        if_exists,
    })
}

fn prepare_from_template(
    args: &Create,
    creator: &DocumentCreator,
) -> Result<Option<PreparedDocument>, String> {
    let variables = parse_variables(
        args.vars_yaml.as_deref(),
        args.vars_json.as_deref(),
        &args.var,
    );

    let template_name = args.template.clone().filter(|name| !name.is_empty());
    if template_name.is_none() {
        eprintln!("error: --template needs a template name, got an empty value");
        std::process::exit(2);
    }

    let if_exists = args.if_exists.clone().unwrap_or(if args.key.is_some() {
        IfExists::Fail
    } else {
        IfExists::Suffix
    });

    creator.prepare(CreateOptions {
        template_name,
        variables,
        key: args.key.clone(),
        if_exists,
        frontmatter: parse_document_frontmatter(&args.set),
        empty_key_error:
            "Generated key is empty. Set the title with --var title=VALUE, or pass an explicit key."
                .to_string(),
    })
}

fn parse_variables(
    vars_yaml: Option<&str>,
    vars_json: Option<&str>,
    assignments: &[String],
) -> Variables {
    use serde_yaml::Value;

    let mut variables = Variables::new();
    let mut body_spelling: Option<String> = None;

    if let Some(raw) = vars_yaml {
        if raw.trim().is_empty() {
            eprintln!("error: --vars-yaml requires a YAML mapping, got an empty value");
            std::process::exit(2);
        }
        let mapping = match serde_yaml::from_str::<Value>(raw) {
            Ok(Value::Mapping(mapping)) => mapping,
            _ => {
                eprintln!("error: invalid --vars-yaml: expected a YAML mapping");
                std::process::exit(2);
            }
        };
        for (name, value) in mapping {
            let name = match name {
                Value::String(name) => name,
                _ => {
                    eprintln!("error: invalid --vars-yaml: every variable name must be a string");
                    std::process::exit(2);
                }
            };
            insert_variable(&mut variables, &mut body_spelling, name, value);
        }
    }

    if let Some(raw) = vars_json {
        if raw.trim().is_empty() {
            eprintln!("error: --vars-json requires a JSON object, got an empty value");
            std::process::exit(2);
        }
        let object = match serde_json::from_str::<serde_json::Value>(raw) {
            Ok(serde_json::Value::Object(object)) => object,
            Ok(_) => {
                eprintln!("error: invalid --vars-json: expected a JSON object");
                std::process::exit(2);
            }
            Err(e) => {
                eprintln!("error: invalid --vars-json: {}", e);
                std::process::exit(2);
            }
        };
        for (name, value) in object {
            let value = serde_yaml::to_value(value).unwrap_or_else(|e| {
                eprintln!("error: invalid --vars-json value for '{}': {}", name, e);
                std::process::exit(2);
            });
            insert_variable(&mut variables, &mut body_spelling, name, value);
        }
    }

    for assign in assignments {
        let (name, raw) = assign.split_once('=').unwrap_or_else(|| {
            eprintln!(
                "error: invalid --var assignment '{}': expected NAME=VALUE{}",
                assign,
                vars_mapping_hint(assign)
            );
            std::process::exit(2);
        });
        if name.is_empty() {
            eprintln!("error: invalid --var assignment '{}': empty name", assign);
            std::process::exit(2);
        }

        insert_variable(
            &mut variables,
            &mut body_spelling,
            name.to_string(),
            Value::String(raw.to_string()),
        );
    }

    variables
}

fn insert_variable(
    variables: &mut Variables,
    body_spelling: &mut Option<String>,
    name: String,
    value: serde_yaml::Value,
) {
    if RESERVED_VARIABLES.contains(&name.as_str()) {
        eprintln!(
            "error: '{}' is computed by iwe and cannot be set as a template variable (reserved: {})",
            name,
            RESERVED_VARIABLES.join(", ")
        );
        std::process::exit(2);
    }

    if value.is_null() {
        eprintln!(
            "error: variable '{}' is null, which would render as the text \"none\"; pass '' for \
             an empty value",
            name
        );
        std::process::exit(2);
    }

    let name = if name == BODY_VARIABLE || name == LEGACY_BODY_VARIABLE {
        if let Some(seen) = body_spelling.as_deref()
            && seen != name
        {
            eprintln!(
                "error: '{}' and '{}' name the same variable; pass only one",
                seen, name
            );
            std::process::exit(2);
        }
        *body_spelling = Some(name.clone());
        BODY_VARIABLE.to_string()
    } else {
        name
    };

    variables.insert(name, value);
}

fn vars_mapping_hint(assign: &str) -> &'static str {
    let mapping_shaped = matches!(
        serde_yaml::from_str::<serde_yaml::Value>(assign),
        Ok(serde_yaml::Value::Mapping(_))
    );
    if mapping_shaped {
        "; use --vars-yaml to pass a whole YAML mapping"
    } else {
        ""
    }
}

fn parse_document_frontmatter(set: &[String]) -> Option<Frontmatter> {
    use serde_yaml::Value;

    if set.is_empty() {
        return None;
    }

    let mut mapping = Frontmatter::new();
    for assign in set {
        let (field, value) = parse_set_assignment(assign)
            .and_then(|(field, value)| {
                check_path_segments(std::slice::from_ref(&field)).map_err(|e| e.to_string())?;
                Ok((field, value))
            })
            .unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                std::process::exit(2);
            });
        mapping.insert(Value::String(field), value);
    }

    Some(mapping)
}

fn open_in_editor(path: &std::path::Path) {
    let editor = env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());

    let status = ProcessCommand::new(&editor).arg(path).status();

    match status {
        Ok(exit_status) => {
            if !exit_status.success() {
                error!("Editor exited with non-zero status");
            }
        }
        Err(e) => {
            error!("Failed to open editor '{}': {}", editor, e);
        }
    }
}

#[tracing::instrument(level = "debug")]
fn tree_command(args: TreeArgs) {
    let config = get_configuration();
    let graph = load_graph(&config);

    let explicit_keys: Vec<Key> = args
        .selector
        .key
        .iter()
        .map(|k| graph.resolve_existing_key(k))
        .collect();
    exit_on_missing_documents(&graph, &explicit_keys);
    let other_selectors = args.selector.has_non_key_clauses();
    let filter_for_narrowing = if other_selectors {
        let mut s = args.selector.clone();
        s.key.clear();
        resolve_filter(&s, &graph)
    } else {
        None
    };
    let filter = filter_for_narrowing;

    let root_keys: Vec<Key> = if let Some(f) = filter {
        let selector_set: std::collections::HashSet<Key> =
            liwe::query::evaluate(&f, &graph).into_iter().collect();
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
    } else if explicit_keys.is_empty() {
        graph.root_keys()
    } else {
        explicit_keys
    };

    match args.format {
        TreeFormat::Json | TreeFormat::Yaml => {
            let project = args.project.clone().or_else(|| args.add_fields.clone());
            let mut trees: Vec<serde_yaml::Mapping> = Vec::new();
            for root_key in &root_keys {
                let mut visited: std::collections::HashSet<Key> = std::collections::HashSet::new();
                if let Some(node) =
                    build_tree_node(&graph, root_key, args.depth, project.as_ref(), &mut visited)
                {
                    trees.push(node);
                }
            }
            match args.format {
                TreeFormat::Yaml => {
                    let yaml = serde_yaml::to_string(&trees).expect("Failed to serialize to YAML");
                    print!("{}", yaml);
                }
                _ => {
                    let json =
                        serde_json::to_string_pretty(&trees).expect("Failed to serialize to JSON");
                    println!("{}", json);
                }
            }
        }
        TreeFormat::Markdown | TreeFormat::Keys => {
            let mut tree_lines: std::collections::BTreeMap<String, Vec<(usize, String)>> =
                std::collections::BTreeMap::new();

            for root_key in &root_keys {
                let root_key_str = root_key.to_string();
                let mut visited: std::collections::HashSet<Key> = std::collections::HashSet::new();
                build_tree_lines(
                    &graph,
                    root_key,
                    1,
                    args.depth,
                    &args.format,
                    &mut visited,
                    &mut tree_lines,
                    &root_key_str,
                );
            }

            for (_root, lines) in tree_lines {
                for (depth, line) in lines {
                    let indent = match args.format {
                        TreeFormat::Markdown => "  ".repeat(depth.saturating_sub(1)),
                        _ => "\t".repeat(depth.saturating_sub(1)),
                    };
                    let prefix = match args.format {
                        TreeFormat::Markdown => format!("{}- ", indent),
                        _ => indent,
                    };
                    println!("{}{}", prefix, line);
                }
            }
        }
    }
}

fn build_tree_node(
    graph: &Graph,
    key: &Key,
    max_depth: u8,
    project: Option<&QueryProjection>,
    visited: &mut std::collections::HashSet<Key>,
) -> Option<serde_yaml::Mapping> {
    use liwe::query::project::{ProjectionContext, apply_projection};

    graph.get_node_id(key)?;

    let title = graph.get_ref_text(key).unwrap_or_default();
    let key_str = key.to_string();
    let already_visited = visited.contains(key);
    if !already_visited {
        visited.insert(key.clone());
    }

    let children: Vec<serde_yaml::Mapping> = if !already_visited && max_depth > 1 {
        let ref_node_ids = graph.get_inclusion_edges_in(key);
        ref_node_ids
            .iter()
            .filter_map(|id| graph.reference_target_key(*id))
            .sorted()
            .filter_map(|ref_key| build_tree_node(graph, &ref_key, max_depth - 1, project, visited))
            .collect()
    } else {
        vec![]
    };

    let mut node = serde_yaml::Mapping::new();
    node.insert(
        serde_yaml::Value::from("key"),
        serde_yaml::Value::from(key_str),
    );
    node.insert(
        serde_yaml::Value::from("title"),
        serde_yaml::Value::from(title),
    );

    if let Some(p) = project {
        let ctx = ProjectionContext::new(graph, key);
        let projected = apply_projection(&ctx, p);
        for (k, v) in projected {
            if let Some(s) = k.as_str()
                && matches!(s, "key" | "title" | "children")
            {
                continue;
            }
            node.insert(k, v);
        }
    }

    let children_value =
        serde_yaml::to_value(&children).unwrap_or_else(|_| serde_yaml::Value::Sequence(Vec::new()));
    node.insert(serde_yaml::Value::from("children"), children_value);

    Some(node)
}

#[allow(clippy::too_many_arguments)]
fn build_tree_lines(
    graph: &Graph,
    key: &Key,
    depth: u8,
    max_depth: u8,
    format: &TreeFormat,
    visited: &mut std::collections::HashSet<Key>,
    tree_lines: &mut std::collections::BTreeMap<String, Vec<(usize, String)>>,
    root_key_str: &str,
) {
    if depth > max_depth {
        return;
    }

    if graph.get_node_id(key).is_none() {
        return;
    }

    let line = match format {
        TreeFormat::Keys => key.to_string(),
        TreeFormat::Markdown => {
            let text = graph.get_ref_text(key).unwrap_or_default();
            format!("[{}]({})", text, key)
        }
        TreeFormat::Json | TreeFormat::Yaml => unreachable!(),
    };

    tree_lines
        .entry(root_key_str.to_string())
        .or_default()
        .push((depth as usize, line));

    if visited.contains(key) {
        return;
    }
    visited.insert(key.clone());

    let ref_node_ids = graph.get_inclusion_edges_in(key);
    let ref_keys: Vec<Key> = ref_node_ids
        .iter()
        .filter_map(|id| graph.reference_target_key(*id))
        .sorted()
        .collect();
    for ref_key in &ref_keys {
        build_tree_lines(
            graph,
            ref_key,
            depth + 1,
            max_depth,
            format,
            visited,
            tree_lines,
            root_key_str,
        );
    }
}

#[tracing::instrument(level = "debug")]
fn normalize_command(args: Normalize) {
    let configuration = get_configuration();

    if args.key.is_empty() {
        if !std::path::Path::new(IWE_MARKER)
            .join("config.toml")
            .exists()
        {
            eprintln!(
                "Error: No IWE project found in the current directory. Run 'iwe init' first, or name the documents to normalize with -k"
            );
            std::process::exit(1);
        }
        let graph = load_graph(&configuration);
        write_graph(graph, &configuration);
        return;
    }

    let workspace_path = get_workspace_path(&configuration);
    for key_str in &args.key {
        let exact_key = Key::from_stripped(key_str);
        let key = if workspace_path
            .join(format!(
                "{}.{}",
                exact_key,
                configuration.format.extension()
            ))
            .is_file()
        {
            exact_key
        } else {
            Key::name(key_str)
        };
        if key_escapes_workspace(key.as_str()) {
            eprintln!(
                "Error: Key '{}' must stay inside the workspace: no leading '/' and no '..' segments",
                key_str
            );
            std::process::exit(1);
        }
        let path = document_file_path(&workspace_path, &key, configuration.format.extension());

        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(_) => {
                eprintln!("Error: Document '{}' not found", key_str);
                std::process::exit(1);
            }
        };

        let normalized = normalize_content(&configuration, &key, &raw);

        match write_file_if_changed(&path, &normalized) {
            Ok(true) => println!("{}", path.display()),
            Ok(false) => continue,
            Err(_) => {
                eprintln!("Error: Failed to write '{}'", path.display());
                std::process::exit(1);
            }
        }
    }
}

#[tracing::instrument(level = "debug")]
fn squash_command(args: Squash) {
    let config = get_configuration();
    let graph = &load_graph(&config);
    let key = graph.resolve_existing_key(&args.key);
    if graph.get_node_id(&key).is_none() {
        eprintln!("Error: Document '{}' not found", args.key);
        std::process::exit(1);
    }
    let mut patch = graph.new_patch();
    let squashed = graph.squash(&key, args.depth);

    patch.build_key_from_iter(&key, TreeIter::new(&squashed));

    print!("{}", patch.export_key(&key).unwrap_or_default())
}

fn write_graph(graph: Graph, configuration: &Configuration) {
    diwe::fs::write_store_at_path(
        &graph.export(),
        &get_workspace_path(configuration),
        configuration.format,
    )
    .expect("Failed to write graph")
}

fn apply_changes(changes: &Changes, configuration: &Configuration) {
    if let Err(e) = diwe::fs::apply_changes(
        changes,
        &get_workspace_path(configuration),
        configuration.format,
    ) {
        eprintln!("Error: Failed to write document file: {}", e);
        std::process::exit(1);
    }
}

fn load_graph(configuration: &Configuration) -> Graph {
    graph_from_path(
        &get_workspace_path(configuration),
        false,
        configuration.format_options(),
        configuration.workspace.frontmatter_document_title.clone(),
    )
    .with_collator(TitleCollator::for_locale(
        configuration.workspace.locale.as_deref(),
    ))
}

fn exit_on_missing_documents(graph: &Graph, keys: &[Key]) {
    if let Err(message) = require_documents(graph, keys) {
        eprintln!("Error: {}", message);
        std::process::exit(1);
    }
}

fn load_search_graph(configuration: &Configuration) -> (Graph, diwe::search::Bm25Index) {
    let graph = load_graph(configuration);
    let index = build_index(&graph, configuration.search_language());
    (graph, index)
}

fn get_workspace_path(configuration: &Configuration) -> PathBuf {
    let current_dir = env::current_dir().expect("to get current dir");

    let mut workspace_path = current_dir;

    if !configuration.workspace.path.is_empty() {
        workspace_path.push(configuration.workspace.path.clone());
    }

    workspace_path
}

fn document_file_path(workspace_path: &Path, key: &Key, extension: &str) -> PathBuf {
    workspace_document_path(workspace_path, key.as_str(), extension).unwrap_or_else(|error| {
        eprintln!("Error: {}", error);
        std::process::exit(1);
    })
}

fn parse_sort_arg(s: &str) -> Result<QuerySort, String> {
    let (head, last) = s.rsplit_once(':').ok_or_else(|| {
        format!(
            "invalid --sort value '{}': expected FIELD:1, FIELD:-1 or FIELD:DIR:COLLATION",
            s
        )
    })?;
    let direction_error = |dir: &str| format!("invalid sort direction '{}': expected 1 or -1", dir);
    let (field, dir, collation) = match (parse_sort_dir(last), head.rsplit_once(':')) {
        (Some(dir), _) => (head, dir, None),
        (None, None) => return Err(direction_error(last)),
        (None, Some((field, dir))) => {
            let dir = parse_sort_dir(dir).ok_or_else(|| direction_error(dir))?;
            let collation = Collation::parse(last).ok_or_else(|| {
                format!(
                    "invalid sort collation '{}': expected 'binary' or a BCP-47 locale tag such as 'sv-SE'",
                    last
                )
            })?;
            (field, dir, Some(collation))
        }
    };
    if field.is_empty() {
        return Err(format!("invalid --sort value '{}': empty field", s));
    }
    let key = FieldPath::from_dotted(field);
    check_path_segments(key.segments()).map_err(|e| e.to_string())?;
    Ok(QuerySort {
        key,
        dir,
        collation,
    })
}

fn parse_sort_dir(value: &str) -> Option<SortDir> {
    match value {
        "1" => Some(SortDir::Asc),
        "-1" => Some(SortDir::Desc),
        _ => None,
    }
}

fn resolve_filter(args: &FilterArgs, graph: &Graph) -> Option<Filter> {
    let base = args.to_filter().unwrap_or_else(|e| {
        eprintln!("error: {}", e);
        std::process::exit(2);
    });
    apply_roots(base, args.roots, graph)
}

fn apply_roots(base: Option<Filter>, roots: bool, graph: &Graph) -> Option<Filter> {
    if !roots {
        return base;
    }
    eprintln!("warning: --roots is deprecated; use --filter '$includedBy: {{ $size: 0 }}'");
    let roots_filter = Filter::Key(liwe::query::KeyOp::In(graph.root_keys()));
    Some(match base {
        Some(f) => Filter::And(vec![f, roots_filter]),
        None => roots_filter,
    })
}

fn get_configuration() -> Configuration {
    let config = load_config().unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    });
    if log::log_enabled!(log::Level::Debug) {
        let formatted_config =
            toml::to_string_pretty(&config).unwrap_or_else(|_| format!("{:#?}", config));
        debug!("using config:\n{}", formatted_config);
    }
    config
}

fn schema_command(args: Schema) {
    match args.command {
        Some(SchemaCommand::Validate(validate)) => schema_validate_command(validate),
        None => schema_infer_command(args.fields),
    }
}

fn schema_infer_command(args: SchemaFields) {
    let config = get_configuration();
    let graph = load_graph(&config);

    let keys: Vec<Key> = match resolve_filter(&args.selector, &graph) {
        Some(filter) => liwe::query::evaluate(&filter, &graph),
        None => {
            let mut k = graph.keys();
            k.sort();
            k
        }
    };

    let mut fields = liwe::schema::infer_schema(&graph, &keys);

    if let Some(ref field_name) = args.field {
        fields.retain(|f| f.name == *field_name || f.name.starts_with(&format!("{}.", field_name)));
    }

    match args.format {
        SchemaFormat::Json => {
            let json = serde_json::to_string_pretty(&fields).expect("Failed to serialize schema");
            println!("{}", json);
        }
        SchemaFormat::Yaml => {
            let yaml = serde_yaml::to_string(&fields).expect("Failed to serialize schema");
            print!("{}", yaml);
        }
        SchemaFormat::Markdown => {
            let output = iwe::schema::render_schema(&fields);
            print!("{}", output);
        }
    }
}

fn schema_validate_command(args: SchemaValidate) {
    let config = get_configuration();
    let graph = load_graph(&config);

    let keys: Vec<Key> = match resolve_filter(&args.selector, &graph) {
        Some(filter) => liwe::query::evaluate(&filter, &graph),
        None => {
            let mut k = graph.keys();
            k.sort();
            k
        }
    };

    if args.explain {
        let result = match &args.schema_file {
            Some(path) => explain_documents_against_file(&graph, &keys, path),
            None => explain_documents(&config, &graph, &keys),
        };
        match result {
            Ok(trace) => print!("{}", trace),
            Err(errors) => {
                for error in errors {
                    eprintln!("error: {}", error);
                }
                std::process::exit(2);
            }
        }
        return;
    }

    let result = match &args.schema_file {
        Some(path) => diwe::schema::validate_documents_against_file(&graph, &keys, path),
        None => diwe::schema::validate_documents(&config, &graph, &keys),
    };

    let run = match result {
        Ok(run) => run,
        Err(errors) => {
            for error in errors {
                eprintln!("error: {}", error);
            }
            std::process::exit(2);
        }
    };

    if run.documents == 0 {
        eprintln!(
            "validated {} document(s) against {} schema(s)",
            run.documents, run.schemas
        );
    }

    let reports = run.reports;
    if reports.is_empty() {
        return;
    }

    match args.format {
        ValidateFormat::Text => print!("{}", render_reports_text(&reports)),
        ValidateFormat::Json => {
            let json = serde_json::to_string_pretty(&reports).expect("Failed to serialize reports");
            println!("{}", json);
        }
    }

    std::process::exit(1);
}

fn gate_pending(config: &Configuration, docs: &[(Key, String)]) {
    match validate_pending_documents(config, docs) {
        Ok(run) if run.reports.is_empty() => {}
        Ok(run) => {
            eprintln!("error: --strict blocked the write: schema validation failed");
            eprint!("{}", render_reports_text(&run.reports));
            std::process::exit(2);
        }
        Err(errors) => {
            for error in errors {
                eprintln!("error: {}", error);
            }
            std::process::exit(2);
        }
    }
}

fn apply_changes_to_graph(graph: &mut Graph, changes: &Changes) {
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

fn warn_stats(config: &Configuration, graph: &Graph, targets: &[Key]) {
    let findings = if targets.is_empty() {
        graph_findings(graph)
    } else {
        let index = build_index(graph, config.search_language());
        mutation_findings(graph, &index, targets)
    };
    for finding in findings {
        eprintln!("stats: {}", finding.render());
    }
}

#[tracing::instrument(level = "debug")]
fn stats_command(args: Stats) {
    let config = get_configuration();
    let graph = load_graph(&config);

    if let Some(StatsCommand::Similarity { threshold }) = args.command {
        let similarity =
            SimilarityIndex::build(&graph, config.search_language()).with_threshold(threshold);
        for (a, b) in similarity.pairs() {
            println!("{}\t{}", a, b);
        }
        return;
    }

    if let Some(key_str) = args.key {
        let normalized_key = graph.resolve_existing_key(&key_str).to_string();
        let key_stats = diwe::stats::KeyStatistics::from_graph(&graph);
        let entry = key_stats.into_iter().find(|s| s.key == normalized_key);
        match entry {
            Some(s) => {
                let similar = if matches!(args.format, StatsFormat::Csv) {
                    Vec::new()
                } else {
                    SimilarityIndex::build(&graph, config.search_language())
                        .similar(&Key::from_stripped(&s.key))
                };
                match args.format {
                    StatsFormat::Markdown => {
                        println!("# {}\n", s.title);
                        println!("- **Key:** {}", s.key);
                        println!("- **Sections:** {}", s.sections);
                        println!("- **Paragraphs:** {}", s.paragraphs);
                        println!("- **Lines:** {}", s.lines);
                        println!("- **Words:** {}", s.words);
                        println!("- **Included by:** {}", s.included_by_count);
                        println!("- **Referenced by:** {}", s.referenced_by_count);
                        println!("- **Incoming edges:** {}", s.incoming_edges_count);
                        println!("- **Includes:** {}", s.includes_count);
                        println!("- **References:** {}", s.references_count);
                        println!("- **Total edges:** {}", s.total_edges_count);
                        println!("- **Bullet lists:** {}", s.bullet_lists);
                        println!("- **Ordered lists:** {}", s.ordered_lists);
                        println!("- **Code blocks:** {}", s.code_blocks);
                        println!("- **Tables:** {}", s.tables);
                        println!("- **Quotes:** {}", s.quotes);
                        for page in &similar {
                            println!("- **Similar page:** {} ({:.2})", page.key, page.score);
                        }
                    }
                    StatsFormat::Csv => {
                        let stdout = std::io::stdout();
                        let mut csv_writer = csv::Writer::from_writer(stdout.lock());
                        csv_writer.serialize(&s).expect("Failed to serialize stats");
                        csv_writer.flush().expect("Failed to flush CSV");
                    }
                    StatsFormat::Json => {
                        let report = KeyStatisticsReport {
                            stats: s,
                            similar_pages: similar,
                        };
                        let json = serde_json::to_string_pretty(&report)
                            .expect("Failed to serialize stats");
                        println!("{}", json);
                    }
                    StatsFormat::Yaml => {
                        let report = KeyStatisticsReport {
                            stats: s,
                            similar_pages: similar,
                        };
                        let yaml =
                            serde_yaml::to_string(&report).expect("Failed to serialize stats");
                        print!("{}", yaml);
                    }
                }
            }
            None => {
                eprintln!("Error: Document '{}' not found", key_str);
                std::process::exit(1);
            }
        }
        return;
    }

    match args.format {
        StatsFormat::Markdown => {
            let stats = GraphStatistics::from_graph(&graph);
            let output = render_stats(&stats);
            print!("{}", output);
        }
        StatsFormat::Csv => {
            let stdout = std::io::stdout();
            if let Err(e) = GraphStatistics::export_csv(&graph, stdout.lock()) {
                error!("Failed to export CSV: {}", e);
                std::process::exit(1);
            }
        }
        StatsFormat::Json => {
            let stats = GraphStatistics::from_graph(&graph);
            let json = serde_json::to_string_pretty(&stats).expect("Failed to serialize stats");
            println!("{}", json);
        }
        StatsFormat::Yaml => {
            let stats = GraphStatistics::from_graph(&graph);
            let yaml = serde_yaml::to_string(&stats).expect("Failed to serialize stats");
            print!("{}", yaml);
        }
    }
}

#[tracing::instrument]
fn export_command(args: Export) {
    let config = get_configuration();
    let graph = load_graph(&config);

    let explicit_keys: Vec<Key> = args
        .selector
        .key
        .iter()
        .map(|s| graph.resolve_existing_key(s))
        .collect();
    exit_on_missing_documents(&graph, &explicit_keys);
    let filter_for_narrowing = if args.selector.has_non_key_clauses() {
        let mut s = args.selector.clone();
        s.key.clear();
        resolve_filter(&s, &graph)
    } else {
        None
    };

    let resolved_keys: Vec<Key> = if let Some(f) = filter_for_narrowing {
        let selector_set: std::collections::HashSet<Key> =
            liwe::query::evaluate(&f, &graph).into_iter().collect();
        let mut v: Vec<Key> = if explicit_keys.is_empty() {
            selector_set.into_iter().collect()
        } else {
            explicit_keys
                .into_iter()
                .filter(|k| selector_set.contains(k))
                .collect()
        };
        v.sort();
        v
    } else {
        explicit_keys
    };

    let data = graph_data::graph_data(resolved_keys, args.depth, &graph);

    let output = match args.format {
        Format::Dot => {
            if args.include_headers {
                dot_details_exporter::export_dot_with_headers(&data)
            } else {
                dot_exporter::export_dot(&data)
            }
        }
    };

    print!("{}", output);
}

#[tracing::instrument(level = "debug")]
fn rename_command(args: Rename) {
    let config = get_configuration();
    let graph = load_graph(&config);

    let old_key = graph.resolve_existing_key(&args.old_key);
    let new_key = Key::name(&args.new_key);
    if key_escapes_workspace(new_key.as_str()) {
        eprintln!(
            "Error: Key '{}' must stay inside the workspace: no leading '/' and no '..' segments",
            args.new_key
        );
        std::process::exit(1);
    }

    let result = match op_rename(&graph, &old_key, &new_key) {
        Ok(changes) => changes,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    let keys_mode = args.format == MutationFormat::Keys || args.keys_legacy;

    if keys_mode {
        for key in result.affected_keys() {
            println!("{}", key);
        }
        if args.dry_run {
            return;
        }
    }

    if !args.quiet && !keys_mode {
        if args.dry_run {
            println!("Would rename '{}' to '{}'", old_key, new_key);
            println!("Would update {} document(s)", result.updates.len());
            for (key, _) in &result.updates {
                println!("  {}", key);
            }
            return;
        }
        println!("Renaming '{}' to '{}'", old_key, new_key);
    }

    if !args.dry_run {
        apply_changes(&result, &config);
        if !args.quiet && !keys_mode {
            println!("Updated {} document(s)", result.updates.len());
        }
    }
}

#[tracing::instrument(level = "debug")]
fn delete_command(args: Delete) {
    use liwe::query::block_update::check_document_expect;

    let config = get_configuration();
    let mut graph = load_graph(&config);

    let doc_expect = args.expect.as_deref().map(parse_cli_expect);
    if args.strict && !args.dry_run && doc_expect.is_none() {
        eprintln!(
            "error: --strict requires the document-level --expect guard; missing: document-level --expect"
        );
        eprintln!(
            "hint: state the expected count — 1 for a precision edit, '{{ min: 1 }}' for a bulk delete that must match, '{{ min: 0 }}' when zero is acceptable"
        );
        std::process::exit(2);
    }

    let targets = resolve_delete_targets(&args, &graph);

    let doc_refs = build_doc_refs(&graph, &targets);
    check_document_expect("delete", doc_expect, &doc_refs).unwrap_or_else(|e| {
        eprintln!("error: {}", e);
        std::process::exit(2);
    });

    let keys_mode = args.format == MutationFormat::Keys || args.keys_legacy;

    if targets.is_empty() {
        if !args.quiet && !keys_mode {
            println!("No documents matched");
        }
        return;
    }

    let combined = delete_all(&graph, &targets).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    });

    if args.strict {
        gate_pending(&config, &pending_from_changes(&combined));
    }

    if keys_mode {
        for key in combined.affected_keys() {
            println!("{}", key);
        }
        if args.dry_run {
            return;
        }
    }

    if !args.quiet && !keys_mode && args.dry_run {
        for target in &targets {
            println!("Would delete '{}'", target);
        }
        println!("Would update {} document(s)", combined.updates.len());
        for (key, _) in &combined.updates {
            println!("  {}", key);
        }
        return;
    }

    if !args.quiet && !keys_mode {
        for target in &targets {
            println!("Deleting '{}'", target);
        }
    }

    if !args.dry_run {
        apply_changes(&combined, &config);
        if args.strict {
            apply_changes_to_graph(&mut graph, &combined);
            warn_stats(&config, &graph, &[]);
        }
        if !args.quiet && !keys_mode {
            println!("Updated {} document(s)", combined.updates.len());
        }
    }
}

fn resolve_delete_targets(args: &Delete, graph: &Graph) -> Vec<Key> {
    let key = args.key.as_ref().or(args.key_flag.as_ref());
    if key.is_none() && args.filter.is_none() {
        eprintln!("Error: provide a KEY (positional or -k) or --filter");
        std::process::exit(1);
    }
    let mut targets: Vec<Key> = Vec::new();
    if let Some(k) = key {
        targets.push(graph.resolve_existing_key(k));
    }
    if let Some(expr) = &args.filter {
        let filter = liwe::query::parse_filter_expression(expr).unwrap_or_else(|e| {
            eprintln!("error: invalid --filter expression: {}", e);
            std::process::exit(2);
        });
        let matched = liwe::query::evaluate(&filter, graph);
        targets.extend(matched);
    }
    targets.sort();
    targets.dedup();
    targets
}

fn get_extract_config(
    config: &Configuration,
    action_name: Option<&str>,
) -> (String, Option<LinkType>) {
    if let Some(name) = action_name {
        if let Some(ActionDefinition::Extract(extract)) = config.actions.get(name) {
            return (extract.key_template.clone(), extract.link_type.clone());
        }
        eprintln!(
            "Error: Action '{}' not found or not an extract action",
            name
        );
        std::process::exit(1);
    }

    let default_extract = config
        .actions
        .iter()
        .filter_map(|(name, action)| match action {
            ActionDefinition::Extract(extract) => Some((name, extract)),
            _ => None,
        })
        .min_by_key(|(name, _)| *name);

    match default_extract {
        Some((_, extract)) => (extract.key_template.clone(), extract.link_type.clone()),
        None => ("{{slug}}".to_string(), Some(LinkType::Markdown)),
    }
}

fn get_inline_config(
    config: &Configuration,
    action_name: Option<&str>,
    as_quote: bool,
    keep_target: bool,
) -> (InlineType, bool) {
    let mut inline_type = InlineType::Section;
    let mut should_keep_target = false;

    if let Some(name) = action_name {
        if let Some(ActionDefinition::Inline(inline)) = config.actions.get(name) {
            inline_type = inline.inline_type.clone();
            should_keep_target = inline.keep_target.unwrap_or(false);
        } else {
            eprintln!("Error: Action '{}' not found or not an inline action", name);
            std::process::exit(1);
        }
    }

    if as_quote {
        inline_type = InlineType::Quote;
    }
    if keep_target {
        should_keep_target = true;
    }

    (inline_type, should_keep_target)
}

fn source_key_argument<'a>(positional: Option<&'a str>, flag: Option<&'a str>) -> &'a str {
    positional
        .or(flag)
        .expect("clap requires the positional KEY or -k")
}

#[tracing::instrument(level = "debug")]
fn extract_command(args: Extract) {
    let config = get_configuration();
    let graph = load_graph(&config);

    let requested_key = source_key_argument(args.key.as_deref(), args.key_flag.as_deref());
    let source_key = graph.resolve_existing_key(requested_key);

    if (&graph).get_node_id(&source_key).is_none() {
        eprintln!("Error: Document '{}' not found", requested_key);
        std::process::exit(1);
    }

    let tree = (&graph).collect(&source_key);

    if args.list {
        for section in sections(&tree) {
            println!("{}: {}", section.number, section.title);
        }
        return;
    }

    let selected = match select_section(&tree, args.section.as_deref(), args.block) {
        Ok(section) => section,
        Err(SelectError::NotFound(query)) => {
            eprintln!("Error: No section matches '{}'", query);
            std::process::exit(1);
        }
        Err(SelectError::Ambiguous(query, matches)) => {
            eprintln!("Error: Multiple sections match '{}':", query);
            for section in &matches {
                eprintln!("  {}: {}", section.number, section.title);
            }
            eprintln!("Use --block <n> to select a specific section.");
            std::process::exit(1);
        }
        Err(SelectError::OutOfRange(block, len)) => {
            eprintln!("Error: Block number {} out of range (1-{})", block, len);
            std::process::exit(1);
        }
        Err(SelectError::NoSelector) => {
            eprintln!("Error: Must specify --section, --block, or --list");
            std::process::exit(1);
        }
    };

    let section_title = selected.title;
    let section_id = selected.id;

    let (key_template, link_type) = get_extract_config(&config, args.action.as_deref());
    let locale = get_locale(config.workspace.locale.as_deref());
    let extract_config = ExtractConfig {
        key_template,
        link_type,
        key_date_format: config
            .workspace
            .date_format
            .clone()
            .unwrap_or_else(|| "%Y-%m-%d".to_string()),
        locale,
    };

    let outcome = match args.new_key.as_deref() {
        Some(requested) => {
            let new_key = Key::name(requested);
            if key_escapes_workspace(new_key.as_str()) {
                eprintln!(
                    "Error: Key '{}' must stay inside the workspace: no leading '/' and no '..' segments",
                    requested
                );
                std::process::exit(1);
            }
            extract_to_key(
                &graph,
                &source_key,
                section_id,
                &new_key,
                extract_config.link_type.as_ref(),
            )
        }
        None => op_extract(
            &graph,
            &source_key,
            section_id,
            &extract_config,
            SystemTime::now(),
        ),
    };

    let result = match outcome {
        Ok(changes) => changes,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    let new_key = result
        .creates
        .first()
        .map(|(k, _)| k.clone())
        .expect("Extract should create a new document");

    let keys_mode = args.format == MutationFormat::Keys || args.keys_legacy;

    if keys_mode {
        for key in result.affected_keys() {
            println!("{}", key);
        }
        if args.dry_run {
            return;
        }
    }

    if !args.quiet && !keys_mode {
        if args.dry_run {
            println!("Would extract section '{}' to '{}'", section_title, new_key);
            println!("Would update '{}'", source_key);
            return;
        }
        println!("Extracting section '{}' to '{}'", section_title, new_key);
    }

    if !args.dry_run {
        apply_changes(&result, &config);
        if !args.quiet && !keys_mode {
            println!("Done");
        }
    }
}

#[tracing::instrument(level = "debug")]
fn inline_command(args: Inline) {
    let config = get_configuration();
    let graph = load_graph(&config);

    let requested_key = source_key_argument(args.key.as_deref(), args.key_flag.as_deref());
    let source_key = graph.resolve_existing_key(requested_key);

    if (&graph).get_node_id(&source_key).is_none() {
        eprintln!("Error: Document '{}' not found", requested_key);
        std::process::exit(1);
    }

    let tree = (&graph).collect(&source_key);

    if args.list {
        for reference in references(&tree, graph.key_index()) {
            println!(
                "{}: [{}]({})",
                reference.number, reference.title, reference.key
            );
        }
        return;
    }

    let selected = match select_reference(
        &tree,
        graph.key_index(),
        args.reference.as_deref(),
        args.block,
    ) {
        Ok(reference) => reference,
        Err(SelectError::NotFound(query)) => {
            eprintln!("Error: No reference matches '{}'", query);
            std::process::exit(1);
        }
        Err(SelectError::Ambiguous(query, matches)) => {
            eprintln!("Error: Multiple references match '{}':", query);
            for reference in &matches {
                eprintln!(
                    "  {}: [{}]({})",
                    reference.number, reference.title, reference.key
                );
            }
            eprintln!("Use --block <n> to select a specific reference.");
            std::process::exit(1);
        }
        Err(SelectError::OutOfRange(block, len)) => {
            eprintln!("Error: Block number {} out of range (1-{})", block, len);
            std::process::exit(1);
        }
        Err(SelectError::NoSelector) => {
            eprintln!("Error: Must specify --reference, --block, or --list");
            std::process::exit(1);
        }
    };

    let ref_text = selected.title;
    let inline_key = selected.key;
    let ref_id = selected.id;

    let (inline_type, should_keep_target) = get_inline_config(
        &config,
        args.action.as_deref(),
        args.as_quote,
        args.keep_target,
    );

    let inline_config = InlineConfig {
        inline_type,
        keep_target: should_keep_target,
    };

    let result = match op_inline(&graph, &source_key, ref_id, &inline_config) {
        Ok(changes) => changes,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    let keys_mode = args.format == MutationFormat::Keys || args.keys_legacy;

    if keys_mode {
        for key in result.affected_keys() {
            println!("{}", key);
        }
        if args.dry_run {
            return;
        }
    }

    if !args.quiet && !keys_mode {
        if args.dry_run {
            println!(
                "Would inline [{}]({}) into '{}'",
                ref_text, inline_key, source_key
            );
            if !should_keep_target {
                println!("Would delete '{}'", inline_key);
                if !result.updates.is_empty() {
                    println!(
                        "Would update {} additional document(s)",
                        result.updates.len() - 1
                    );
                }
            }
            return;
        }
        println!(
            "Inlining [{}]({}) into '{}'",
            ref_text, inline_key, source_key
        );
    }

    if !args.dry_run {
        apply_changes(&result, &config);
        if !args.quiet && !keys_mode {
            println!("Done");
        }
    }
}

struct BlockEdit<'a> {
    op: &'static str,
    flag: &'static str,
    shape: &'static str,
    example: &'static str,
    arg: &'a str,
}

const CONTENT_SHAPE: &str = "{ <selector>, content: <markdown> }";
const CONTENT_EXAMPLE: &str = "{ $header: Notes, content: \"[Title](notes/slug)\" }";

impl Update {
    fn block_edits(&self) -> Vec<BlockEdit<'_>> {
        [
            (
                "$replace",
                "--replace",
                CONTENT_SHAPE,
                CONTENT_EXAMPLE,
                &self.replace,
            ),
            (
                "$replaceText",
                "--replace-text",
                "{ <selector>, from: <text>, to: <text> }",
                "{ $header: Notes, from: \"old\", to: \"new\" }",
                &self.replace_text,
            ),
            (
                "$insertBefore",
                "--insert-before",
                CONTENT_SHAPE,
                CONTENT_EXAMPLE,
                &self.insert_before,
            ),
            (
                "$insertAfter",
                "--insert-after",
                CONTENT_SHAPE,
                CONTENT_EXAMPLE,
                &self.insert_after,
            ),
            (
                "$append",
                "--append",
                CONTENT_SHAPE,
                CONTENT_EXAMPLE,
                &self.append,
            ),
            (
                "$delete",
                "--delete",
                "{ <selector> }",
                "{ $header: Notes }",
                &self.delete,
            ),
        ]
        .into_iter()
        .filter_map(|(op, flag, shape, example, value)| {
            value.as_deref().map(|arg| BlockEdit {
                op,
                flag,
                shape,
                example,
                arg,
            })
        })
        .collect()
    }
}

fn block_edit_value(edit: &BlockEdit) -> serde_yaml::Value {
    use serde_yaml::Value;
    let parsed = serde_yaml::from_str::<Value>(edit.arg);
    let problem = match parsed {
        Ok(Value::Mapping(mapping)) => return Value::Mapping(mapping),
        Ok(other) => format!("expected a YAML mapping, got {}", yaml_kind(&other)),
        Err(error) => error.to_string(),
    };
    eprintln!("error: invalid {} argument: {}", edit.flag, problem);
    eprintln!(
        "hint: {} takes one YAML mapping '{}', e.g. {} '{}'; quote a value that contains brackets or colons",
        edit.flag, edit.shape, edit.flag, edit.example
    );
    std::process::exit(2);
}

fn yaml_kind(value: &serde_yaml::Value) -> &'static str {
    use serde_yaml::Value;
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Sequence(_) => "a sequence",
        Value::Mapping(_) => "a mapping",
        Value::Tagged(_) => "a tagged value",
    }
}

#[tracing::instrument(level = "debug")]
fn update_command(args: Update) {
    let body_mode = args.content.is_some();
    let mutation_mode =
        !args.set.is_empty() || !args.unset.is_empty() || !args.block_edits().is_empty();

    if body_mode && (mutation_mode || args.filter.is_some()) {
        eprintln!("error: --content cannot be combined with mutation flags");
        std::process::exit(1);
    }
    if !body_mode && !mutation_mode {
        eprintln!(
            "error: provide either --content (body overwrite) or a mutation flag \
             (--set/--unset/--replace/--replace-text/--insert-before/--insert-after/--append/--delete)"
        );
        std::process::exit(1);
    }

    if body_mode {
        update_body(args);
    } else {
        update_mutation(args);
    }
}

fn update_body(args: Update) {
    use liwe::query::block_update::check_document_expect;

    let config = get_configuration();
    let mut graph = load_graph(&config);

    let key_str = match args.key.as_slice() {
        [single] => single.clone(),
        [] => {
            eprintln!("error: -k/--key is required for body-overwrite mode");
            std::process::exit(1);
        }
        _ => {
            eprintln!("error: body-overwrite mode takes exactly one -k/--key");
            std::process::exit(1);
        }
    };
    let key = graph.resolve_existing_key(&key_str);
    if (&graph).get_node_id(&key).is_none() {
        eprintln!("error: document '{}' not found", key_str);
        std::process::exit(1);
    }

    let doc_expect = args.expect.as_deref().map(parse_cli_expect);
    let doc_refs = build_doc_refs(&graph, std::slice::from_ref(&key));
    check_document_expect("update", doc_expect, &doc_refs).unwrap_or_else(|e| {
        eprintln!("error: {}", e);
        std::process::exit(2);
    });

    let raw = args.content.expect("body mode implies content present");
    let content = if raw == "-" {
        let stdin_content = read_stdin_if_available();
        if stdin_content.is_empty() {
            eprintln!("error: '--content -' requires content piped via stdin");
            std::process::exit(1);
        }
        stdin_content
    } else {
        raw
    };

    let content_len = content.len();
    let workspace_path = get_workspace_path(&config);
    let file_path = document_file_path(&workspace_path, &key, config.format.extension());

    let existing = std::fs::read_to_string(&file_path).unwrap_or_default();
    let output = if split_raw_frontmatter(&content).0.is_some() {
        content
    } else {
        match split_raw_frontmatter(&existing).0 {
            Some(fm) => format!("{}{}", fm, content),
            None => content,
        }
    };
    let output = normalize_content(&config, &key, &output);
    let changed = output != existing;

    if args.strict && changed {
        gate_pending(&config, &[(key.clone(), output.clone())]);
    }

    if !changed {
        if !args.quiet {
            println!("'{}' unchanged", key_str);
        }
        return;
    }

    if args.dry_run {
        if !args.quiet {
            println!("Would update '{}' ({} bytes)", key_str, content_len);
        }
        return;
    }

    if let Some(parent) = file_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }

    std::fs::write(&file_path, &output).expect("Failed to write document file");

    if args.strict {
        graph.update_document(key.clone(), output.clone());
        warn_stats(&config, &graph, std::slice::from_ref(&key));
    }

    if !args.quiet {
        println!("Updated '{}'", key_str);
    }
}

fn update_mutation(args: Update) {
    use liwe::query::block_update::check_document_expect;
    use liwe::query::wire::RawUpdate;
    use liwe::query::{
        FindOp, Operation, Outcome, UpdateOp, build_update_doc, check_frontmatter_parsed,
        execute as run_op,
    };
    use serde_yaml::{Mapping, Value};

    let config = get_configuration();
    let mut graph = load_graph(&config);

    let mut conjuncts: Vec<Filter> = Vec::new();
    let parsed_filter = args.filter.as_ref().map(|expr| {
        liwe::query::parse_filter_expression(expr).unwrap_or_else(|e| {
            eprintln!("error: invalid --filter expression: {}", e);
            std::process::exit(2);
        })
    });
    if !args.key.is_empty()
        && let Some(parsed) = parsed_filter.as_ref()
        && filter_has_top_level_key_predicate(parsed)
    {
        eprintln!(
            "error: -k / --key conflicts with a $key predicate at the top level of --filter; \
                     use --filter '$or: [{{$key: a}}, {{$key: b}}]' for OR-of-keys, or pick one source"
        );
        std::process::exit(2);
    }
    if let Some(parsed) = parsed_filter {
        conjuncts.push(parsed);
    }
    let named_keys: Vec<Key> = args
        .key
        .iter()
        .map(|k| graph.resolve_existing_key(k))
        .collect();
    exit_on_missing_documents(&graph, &named_keys);
    match named_keys.len() {
        0 => {}
        1 => conjuncts.push(Filter::Key(liwe::query::KeyOp::Eq(named_keys[0].clone()))),
        _ => conjuncts.push(Filter::Key(liwe::query::KeyOp::In(named_keys))),
    }
    if conjuncts.is_empty() {
        eprintln!("error: --filter or -k/--key required for mutation mode");
        std::process::exit(1);
    }
    let filter = if conjuncts.len() == 1 {
        conjuncts.into_iter().next().unwrap()
    } else {
        Filter::And(conjuncts)
    };

    let mut update_map = Mapping::new();
    for edit in args.block_edits() {
        let value = block_edit_value(&edit);
        update_map.insert(Value::String(edit.op.to_string()), value);
    }

    let mut set_map = Mapping::new();
    for assign in &args.set {
        let (field, value) = parse_set_assignment(assign).unwrap_or_else(|e| {
            eprintln!("error: {}", e);
            std::process::exit(2);
        });
        set_map.insert(Value::String(field), value);
    }
    merge_update_operator(&mut update_map, "$set", set_map);

    let mut unset_map = Mapping::new();
    for field in &args.unset {
        unset_map.insert(Value::String(field.clone()), Value::String(String::new()));
    }
    merge_update_operator(&mut update_map, "$unset", unset_map);

    let update_doc = build_update_doc(RawUpdate(update_map)).unwrap_or_else(|e| {
        eprintln!("error: invalid update: {}", e);
        std::process::exit(2);
    });

    let doc_expect = args.expect.as_deref().map(parse_cli_expect);

    if args.strict && !args.dry_run {
        enforce_strict_update(doc_expect.is_some(), &update_doc);
    }

    let workspace_path = get_workspace_path(&config);
    let ext = config.format.extension();

    let (matched, docs): (usize, Vec<(Key, String)>) = if update_doc.block_ops.is_empty() {
        let find_op = FindOp::new().filter(filter);
        let outcome = run_op(&Operation::Find(find_op), &graph).expect("find query does not fail");
        let keys: Vec<Key> = match outcome {
            Outcome::Find { matches, .. } => matches.into_iter().map(|m| m.key).collect(),
            _ => unreachable!(),
        };
        let doc_refs = build_doc_refs(&graph, &keys);
        check_document_expect("update", doc_expect, &doc_refs).unwrap_or_else(|e| {
            eprintln!("error: {}", e);
            std::process::exit(2);
        });
        check_frontmatter_parsed(&graph, &keys).unwrap_or_else(|e| {
            eprintln!("error: {}", e);
            std::process::exit(2);
        });
        let matched = keys.len();
        let docs = keys
            .into_iter()
            .filter_map(|key| {
                let file_path = document_file_path(&workspace_path, &key, ext);
                let raw_content = std::fs::read_to_string(&file_path).ok()?;
                let (_, body) = split_raw_frontmatter(&raw_content);
                let original = graph.frontmatter(&key).cloned().unwrap_or_default();
                let mut mapping = original.clone();
                liwe::query::update::apply(&update_doc, &mut mapping);
                if mapping == original {
                    return None;
                }
                let yaml = if mapping.is_empty() {
                    String::new()
                } else {
                    let serialized = serde_yaml::to_string(&mapping).unwrap_or_default();
                    format!("---\n{}---\n", serialized)
                };
                Some((key, format!("{}{}", yaml, body)))
            })
            .collect();
        (matched, docs)
    } else {
        let mut op = UpdateOp::new(filter, update_doc);
        if let Some(expect) = doc_expect {
            op = op.expect(expect);
        }
        let outcome = run_op(&Operation::Update(op), &graph).unwrap_or_else(|e| {
            eprintln!("error: {}", e);
            std::process::exit(2);
        });
        match outcome {
            Outcome::Update { matched, changes } => (matched, changes),
            _ => unreachable!(),
        }
    };

    if args.strict {
        gate_pending(&config, &docs);
    }

    let changed = write_changed_documents(&workspace_path, ext, &docs, args.dry_run);

    if args.strict && !args.dry_run {
        let targets: Vec<Key> = docs.iter().map(|(key, _)| key.clone()).collect();
        for (key, content) in &docs {
            graph.update_document(key.clone(), content.clone());
        }
        warn_stats(&config, &graph, &targets);
    }

    report_mutation(args.quiet, args.dry_run, matched, changed);
}

fn parse_cli_expect(arg: &str) -> liwe::query::Expect {
    let value: serde_yaml::Value = serde_yaml::from_str(arg).unwrap_or_else(|e| {
        eprintln!("error: invalid --expect: {}", e);
        std::process::exit(2);
    });
    liwe::query::parse_expect(&value).unwrap_or_else(|e| {
        eprintln!("error: invalid --expect: {}", e);
        std::process::exit(2);
    })
}

fn build_doc_refs(graph: &Graph, keys: &[Key]) -> Vec<liwe::query::block_update::DocRef> {
    keys.iter()
        .map(|key| liwe::query::block_update::DocRef {
            key: key.to_string(),
            title: graph.get_key_title(key).unwrap_or_else(|| key.to_string()),
        })
        .collect()
}

fn enforce_strict_update(has_doc_expect: bool, update_doc: &liwe::query::Update) {
    let mut missing: Vec<String> = Vec::new();
    if !has_doc_expect {
        missing.push("document-level --expect".to_string());
    }
    for block_op in &update_doc.block_ops {
        if block_op.expect.is_none() {
            missing.push(format!("{} expect", block_op.op.name()));
        }
    }
    if !missing.is_empty() {
        eprintln!(
            "error: --strict requires an expect guard on every mutating application; missing: {}",
            missing.join(", ")
        );
        eprintln!(
            "hint: state the expected count — 1 for a precision edit, '{{ min: 1 }}' for a bulk edit that must match, '{{ min: 0 }}' when zero is acceptable"
        );
        std::process::exit(2);
    }
}

fn write_changed_documents(
    workspace_path: &std::path::Path,
    ext: &str,
    docs: &[(Key, String)],
    dry_run: bool,
) -> usize {
    let mut changed = 0;
    for (key, content) in docs {
        let file_path = document_file_path(workspace_path, key, ext);
        let existing = std::fs::read_to_string(&file_path).unwrap_or_default();
        if *content == existing {
            continue;
        }
        if !dry_run {
            if let Some(parent) = file_path.parent() {
                std::fs::create_dir_all(parent).ok();
            }
            std::fs::write(&file_path, content).expect("Failed to write document file");
        }
        changed += 1;
    }
    changed
}

fn report_mutation(quiet: bool, dry_run: bool, matched: usize, changed: usize) {
    if quiet {
        return;
    }
    if matched == 0 {
        println!("No documents matched");
        return;
    }
    if changed == matched {
        let verb = if dry_run { "Would update" } else { "Updated" };
        println!("{} {} document(s)", verb, changed);
    } else {
        let tail = if dry_run { "would change" } else { "changed" };
        println!("Matched {} document(s), {} {}", matched, changed, tail);
    }
}

fn merge_update_operator(
    update_map: &mut serde_yaml::Mapping,
    key: &str,
    fields: serde_yaml::Mapping,
) {
    use serde_yaml::Value;
    if fields.is_empty() {
        return;
    }
    let entry = update_map
        .entry(Value::String(key.to_string()))
        .or_insert_with(|| Value::Mapping(serde_yaml::Mapping::new()));
    if let Value::Mapping(existing) = entry {
        for (k, v) in fields {
            existing.insert(k, v);
        }
    }
}

fn filter_has_top_level_key_predicate(filter: &Filter) -> bool {
    match filter {
        Filter::Key(_) => true,
        Filter::And(children) => children.iter().any(filter_has_top_level_key_predicate),
        _ => false,
    }
}

fn parse_set_assignment(s: &str) -> Result<(String, serde_yaml::Value), String> {
    let (field, value) = s
        .split_once('=')
        .ok_or_else(|| format!("invalid --set assignment '{}': expected FIELD=VALUE", s))?;
    if field.is_empty() {
        return Err(format!("invalid --set assignment '{}': empty field", s));
    }
    let yaml_value: serde_yaml::Value = serde_yaml::from_str(value)
        .map_err(|e| format!("invalid --set value for '{}': {}", field, e))?;
    Ok((field.to_string(), yaml_value))
}

#[tracing::instrument(level = "debug")]
fn attach_command(args: Attach) {
    let config = get_configuration();
    let dates = config.template_dates(SystemTime::now());

    if args.list {
        for (name, action) in &config.actions {
            if let ActionDefinition::Attach(a) = action {
                let target = match render_attach_key(&a.key_template, &dates) {
                    Ok(target) => target,
                    Err(e) => {
                        eprintln!("Error: action '{}': {}", name, e);
                        std::process::exit(1);
                    }
                };
                println!("{}\t{}\t{}", name, a.title, target);
            }
        }
        return;
    }

    if args.to.is_empty() {
        eprintln!("Error: --to <ACTION> is required when not in --list mode (repeatable)");
        std::process::exit(1);
    }
    let source_key_str = args.key.clone().unwrap_or_else(|| {
        eprintln!("Error: --key is required when not in --list mode");
        std::process::exit(1)
    });
    let graph = load_graph(&config);
    let source_key = graph.resolve_existing_key(&source_key_str);
    if (&graph).get_node_id(&source_key).is_none() {
        eprintln!("Error: Source document '{}' not found", source_key_str);
        std::process::exit(1);
    }

    let reference_text = (&graph)
        .get_key_title(&source_key)
        .unwrap_or_else(|| source_key_str.clone());

    let workspace_path = get_workspace_path(&config);

    for action_name in &args.to {
        let attach = match config.actions.get(action_name) {
            Some(ActionDefinition::Attach(a)) => a.clone(),
            Some(_) => {
                eprintln!("Error: Action '{}' is not an attach action", action_name);
                std::process::exit(1);
            }
            None => {
                eprintln!("Error: Action '{}' not found", action_name);
                std::process::exit(1);
            }
        };

        let target_key_str = match render_attach_key(&attach.key_template, &dates) {
            Ok(target) => target,
            Err(e) => {
                eprintln!("Error: action '{}': {}", action_name, e);
                std::process::exit(1);
            }
        };
        let target_key = graph.resolve_existing_key(&target_key_str);

        let (new_content, creating) =
            match attach_reference(&graph, &target_key, &source_key, &reference_text) {
                AttachTarget::AlreadyAttached => continue,
                AttachTarget::Update(content) => (content, false),
                AttachTarget::Create(body) => {
                    match render_attach_document(&attach.document_template, &body, &dates) {
                        Ok(content) => (content, true),
                        Err(e) => {
                            eprintln!("Error: action '{}': {}", action_name, e);
                            std::process::exit(1);
                        }
                    }
                }
            };

        if args.dry_run {
            if !args.quiet {
                println!("Would attach '{}' to '{}'", source_key_str, target_key);
            }
            continue;
        }

        let target_path =
            document_file_path(&workspace_path, &target_key, config.format.extension());
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let written = if creating {
            write_new_file(&target_path, &new_content)
        } else {
            std::fs::write(&target_path, &new_content)
        };
        match written {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                eprintln!(
                    "Error: '{}' exists but is not indexed; refusing to overwrite it",
                    target_key
                );
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!("Error: Failed to write '{}': {}", target_path.display(), e);
                std::process::exit(1);
            }
        }

        if !args.quiet {
            println!(
                "Attached '{}' to '{}' as [{}]",
                source_key_str, target_key, reference_text
            );
        }
    }
}

fn render_attach_key(template: &str, dates: &TemplateDates) -> Result<String, String> {
    use minijinja::{Environment, context};
    Environment::new()
        .template_from_str(template)
        .map_err(|e| format!("invalid key template: {}", e))?
        .render(context! {
            today => &dates.key_today,
            now => &dates.key_now,
        })
        .map_err(|e| format!("key template rendering failed: {}", e))
}

fn render_attach_document(
    template: &str,
    content: &str,
    dates: &TemplateDates,
) -> Result<String, String> {
    use minijinja::{Environment, context};
    Environment::new()
        .template_from_str(template)
        .map_err(|e| format!("invalid document template: {}", e))?
        .render(context! {
            today => &dates.content_today,
            now => &dates.content_now,
            content => content,
        })
        .map_err(|e| format!("document template rendering failed: {}", e))
}

#[cfg(test)]
mod prompt_tests {
    use clap::CommandFactory;
    use iwe::internal::claude::enable::{STARTER_BODY, TYPED_BODY};
    use iwe::internal::claude::prompt::{PROMPTS, invocations, unknown_invocations};

    use super::{App, help};

    #[test]
    fn prompts_only_invoke_commands_this_binary_has() {
        let mut app = App::command();
        app.build();
        let bodies: Vec<(&str, &str)> = PROMPTS
            .iter()
            .copied()
            .chain([
                ("docs agent", help::docs::AGENT),
                ("enable starter", STARTER_BODY),
                ("enable typed", TYPED_BODY),
            ])
            .collect();
        for (name, body) in &bodies {
            assert!(
                invocations(body).len() >= 5,
                "{name} should reference the CLI more than {} times",
                invocations(body).len()
            );
        }
        let problems: Vec<String> = bodies
            .iter()
            .flat_map(|(name, body)| {
                unknown_invocations(&app, body)
                    .into_iter()
                    .map(move |problem| format!("{name}: {problem}"))
            })
            .collect();
        assert!(problems.is_empty(), "\n{}", problems.join("\n"));
    }

    #[test]
    fn every_prompt_name_is_served() {
        use super::PromptName;
        use clap::ValueEnum;
        let served: Vec<&str> = PROMPTS.iter().map(|(name, _)| *name).collect();
        for variant in PromptName::value_variants() {
            assert!(
                served.contains(&variant.as_str()),
                "{} has no body",
                variant.as_str()
            );
        }
        assert_eq!(PromptName::value_variants().len(), PROMPTS.len());
    }
}
