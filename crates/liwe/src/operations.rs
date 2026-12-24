mod attach;
mod changes;
mod config;
mod delete;
mod extract;
mod footnotes;
mod fragment;
mod inline;
mod rename;
mod select;
mod util;

pub use attach::{AttachTarget, attach_reference};
pub use changes::{Changes, OperationError};
pub use config::{ExtractConfig, InlineConfig};
pub use delete::{delete, delete_all};
pub use extract::{extract, extract_all, extract_to_key};
pub use fragment::{ParsedFragment, defined_footnote_labels, parse_fragment_in_page};
pub use inline::inline;
pub use rename::rename;
pub use select::{
    InclusionRef, SectionRef, SelectError, references, sections, select_reference, select_section,
};
pub use util::{
    KeyFormatContext, ensure_unique_key, format_target_key, heading_anchor, heading_anchors,
    render_key_template, string_to_slug,
};
