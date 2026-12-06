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

pub use attach::{attach_reference, AttachTarget};
pub use changes::{Changes, OperationError};
pub use config::{ExtractConfig, InlineConfig};
pub use delete::{delete, delete_all};
pub use extract::{extract, extract_all};
pub use fragment::{defined_footnote_labels, parse_fragment_in_page, ParsedFragment};
pub use inline::inline;
pub use rename::rename;
pub use select::{
    extractable_sections, references, sections, select_reference, select_section, InclusionRef,
    SectionRef, SelectError,
};
pub use util::{format_target_key, string_to_slug, KeyFormatContext};
