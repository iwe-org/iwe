use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::document::LinkType;
use crate::markdown::reader::{markdown_events, single_paragraph_events};
use crate::model::autolink_body;
use crate::model::config::{Format, MarkdownOptions};
use crate::model::document::{DocumentInline, DocumentInlines, MathType};
use crate::model::reference::{Reference, ReferenceType, Target};
use crate::model::{InlinesContext, Lang, Title, WorkspaceUrl, document_url};

pub type Inlines = Vec<Inline>;

pub type FootnoteLabels = HashSet<String>;

pub fn footnote_label_key(label: &str) -> String {
    label.to_lowercase()
}

pub fn footnote_labels_match(left: &str, right: &str) -> bool {
    footnote_label_key(left) == footnote_label_key(right)
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Attributes {
    pub id: String,
    pub classes: Vec<String>,
    pub pairs: Vec<(String, String)>,
}

impl Attributes {
    pub fn is_empty(&self) -> bool {
        self.id.is_empty() && self.classes.is_empty() && self.pairs.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Inline {
    Code(Option<Lang>, String),
    Emph(Inlines),
    Image(WorkspaceUrl, Title, LinkType, Inlines),
    LineBreak,
    Link(WorkspaceUrl, Title, LinkType, Inlines),
    Reference(Reference),
    Math(MathType, String),
    RawInline(Lang, String),
    SmallCaps(Inlines),
    SoftBreak,
    Space,
    Str(String),
    Strikeout(Inlines),
    Strong(Inlines),
    Subscript(Inlines),
    Superscript(Inlines),
    Underline(Inlines),
    Mark(Inlines),
    Insert(Inlines),
    Delete(Inlines),
    Symbol(String),
    Span(Attributes, Inlines),
    Comment(String),
    FootnoteReference(String),
}

impl From<&str> for Inline {
    fn from(s: &str) -> Self {
        Inline::Str(s.to_string())
    }
}

impl From<String> for Inline {
    fn from(s: String) -> Self {
        Inline::Str(s)
    }
}

impl Inline {
    pub fn from_string(str: &str) -> Inlines {
        vec![Inline::Str(str.to_string())]
    }
    pub fn to_markdown(&self, options: &MarkdownOptions) -> String {
        let mut out = String::new();
        let labels = FootnoteLabels::default();
        let ctx = EscapeCtx::for_inlines(
            std::slice::from_ref(self),
            options,
            LineKind::Inline,
            &labels,
        );
        render_inline(self, &[], options, &mut out, LinePos::Mid, ctx);
        out
    }
    pub fn plain_text(&self) -> String {
        match self {
            Inline::Str(text) => text.clone(),
            Inline::Emph(emph) => to_plain_text(emph),
            Inline::Underline(underline) => to_plain_text(underline),
            Inline::Strong(strong) => to_plain_text(strong),
            Inline::Strikeout(strikeout) => to_plain_text(strikeout),
            Inline::Superscript(superscript) => to_plain_text(superscript),
            Inline::Subscript(subscript) => to_plain_text(subscript),
            Inline::SmallCaps(small_caps) => to_plain_text(small_caps),
            Inline::Mark(inner) | Inline::Insert(inner) | Inline::Delete(inner) => {
                to_plain_text(inner)
            }
            Inline::Span(_, inner) => to_plain_text(inner),
            Inline::Symbol(text) => format!(":{}:", text),
            Inline::Code(_, text) => text.clone(),
            Inline::Space => " ".into(),
            Inline::SoftBreak => "\n".into(),
            Inline::LineBreak => "\n".into(),
            Inline::Link(_, _, _, inlines) => to_plain_text(inlines),
            Inline::Reference(reference) => reference.text(),
            Inline::Image(_, _, _, inlines) => to_plain_text(inlines),
            Inline::RawInline(_, content) => content.clone(),
            _ => "".into(),
        }
    }

    pub fn targets(&self) -> Vec<Target> {
        match self {
            Inline::Reference(reference) => vec![reference.target.clone()],
            _ => self
                .children()
                .map(|children| {
                    children
                        .iter()
                        .flat_map(|inline| inline.targets())
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    /// URLs of plain links (not references) in this inline and the inlines it contains.
    pub fn link_urls(&self) -> Vec<WorkspaceUrl> {
        let nested = self
            .children()
            .map(|children| {
                children
                    .iter()
                    .flat_map(|inline| inline.link_urls())
                    .collect()
            })
            .unwrap_or_default();
        match self {
            Inline::Link(url, _, _, _) => std::iter::once(url.clone()).chain(nested).collect(),
            _ => nested,
        }
    }

    fn children(&self) -> Option<&Inlines> {
        match self {
            Inline::Emph(inner)
            | Inline::Underline(inner)
            | Inline::Strong(inner)
            | Inline::Strikeout(inner)
            | Inline::Superscript(inner)
            | Inline::Subscript(inner)
            | Inline::SmallCaps(inner)
            | Inline::Mark(inner)
            | Inline::Insert(inner)
            | Inline::Delete(inner)
            | Inline::Span(_, inner)
            | Inline::Link(_, _, _, inner)
            | Inline::Image(_, _, _, inner) => Some(inner),
            _ => None,
        }
    }

    pub fn normalize(&self, context: impl InlinesContext) -> Inline {
        match self {
            Inline::Emph(emph) => Inline::Emph(
                emph.iter()
                    .map(|inline| inline.normalize(context))
                    .collect(),
            ),

            Inline::Strong(emph) => Inline::Strong(
                emph.iter()
                    .map(|inline| inline.normalize(context))
                    .collect(),
            ),
            Inline::Underline(emph) => Inline::Underline(
                emph.iter()
                    .map(|inline| inline.normalize(context))
                    .collect(),
            ),

            Inline::Strikeout(emph) => Inline::Strikeout(
                emph.iter()
                    .map(|inline| inline.normalize(context))
                    .collect(),
            ),
            Inline::Superscript(emph) => Inline::Superscript(
                emph.iter()
                    .map(|inline| inline.normalize(context))
                    .collect(),
            ),
            Inline::Subscript(emph) => Inline::Subscript(
                emph.iter()
                    .map(|inline| inline.normalize(context))
                    .collect(),
            ),
            Inline::SmallCaps(emph) => Inline::SmallCaps(
                emph.iter()
                    .map(|inline| inline.normalize(context))
                    .collect(),
            ),
            Inline::Mark(inner) => {
                Inline::Mark(inner.iter().map(|i| i.normalize(context)).collect())
            }
            Inline::Insert(inner) => {
                Inline::Insert(inner.iter().map(|i| i.normalize(context)).collect())
            }
            Inline::Delete(inner) => {
                Inline::Delete(inner.iter().map(|i| i.normalize(context)).collect())
            }
            Inline::Span(attr, inner) => Inline::Span(
                attr.clone(),
                inner.iter().map(|i| i.normalize(context)).collect(),
            ),
            Inline::Reference(reference) => {
                let inlines = match reference.reference_type {
                    ReferenceType::Regular if context.normalize_ref_text() => reference
                        .target
                        .path_key()
                        .and_then(|key| context.get_ref_title(key))
                        .map(|title| text_to_inlines(&title))
                        .unwrap_or_else(|| reference.inlines.clone()),
                    ReferenceType::Regular | ReferenceType::WikiLinkPiped => {
                        reference.inlines.clone()
                    }
                    ReferenceType::WikiLink => Vec::new(),
                };

                let display_url = match reference.reference_type {
                    ReferenceType::WikiLink | ReferenceType::WikiLinkPiped => {
                        Some(context.wiki_display(&reference.target))
                    }
                    ReferenceType::Regular => None,
                };

                Inline::Reference(Reference {
                    target: reference.target.clone(),
                    inlines,
                    reference_type: reference.reference_type,
                    display_url,
                    comments: reference.comments.clone(),
                })
            }
            _ => self.clone(),
        }
    }

    pub fn rewrite_targets(&self, rewrite: &dyn Fn(&Target) -> Option<Target>) -> Inline {
        let map = |inner: &Inlines| -> Inlines {
            inner
                .iter()
                .map(|inline| inline.rewrite_targets(rewrite))
                .collect()
        };
        match self {
            Inline::Emph(inner) => Inline::Emph(map(inner)),
            Inline::Strong(inner) => Inline::Strong(map(inner)),
            Inline::Underline(inner) => Inline::Underline(map(inner)),
            Inline::Strikeout(inner) => Inline::Strikeout(map(inner)),
            Inline::Superscript(inner) => Inline::Superscript(map(inner)),
            Inline::Subscript(inner) => Inline::Subscript(map(inner)),
            Inline::SmallCaps(inner) => Inline::SmallCaps(map(inner)),
            Inline::Mark(inner) => Inline::Mark(map(inner)),
            Inline::Insert(inner) => Inline::Insert(map(inner)),
            Inline::Delete(inner) => Inline::Delete(map(inner)),
            Inline::Span(attr, inner) => Inline::Span(attr.clone(), map(inner)),
            Inline::Link(url, title, link_type, inner) => {
                Inline::Link(url.clone(), title.clone(), *link_type, map(inner))
            }
            Inline::Image(url, title, link_type, inner) => {
                Inline::Image(url.clone(), title.clone(), *link_type, map(inner))
            }
            Inline::Reference(reference) => match rewrite(&reference.target) {
                Some(target) => Inline::Reference(Reference {
                    target,
                    inlines: map(&reference.inlines),
                    reference_type: reference.reference_type,
                    display_url: None,
                    comments: reference.comments.clone(),
                }),
                None => Inline::Reference(Reference {
                    inlines: map(&reference.inlines),
                    ..reference.clone()
                }),
            },
            _ => self.clone(),
        }
    }

    pub fn is_ref(&self) -> bool {
        matches!(self, Inline::Reference(_))
    }

    pub fn collect_footnote_references(&self, labels: &mut Vec<String>) {
        match self {
            Inline::FootnoteReference(label) => labels.push(label.clone()),
            Inline::Reference(reference) => reference
                .inlines
                .iter()
                .for_each(|inline| inline.collect_footnote_references(labels)),
            other => {
                if let Some(children) = other.children() {
                    children
                        .iter()
                        .for_each(|inline| inline.collect_footnote_references(labels));
                }
            }
        }
    }

    pub fn with_footnote_labels_renamed(&self, renames: &HashMap<String, String>) -> Inline {
        let map = |inner: &Inlines| -> Inlines {
            inner
                .iter()
                .map(|inline| inline.with_footnote_labels_renamed(renames))
                .collect()
        };
        match self {
            Inline::FootnoteReference(label) => Inline::FootnoteReference(
                renames
                    .get(&footnote_label_key(label))
                    .cloned()
                    .unwrap_or_else(|| label.clone()),
            ),
            Inline::Emph(inner) => Inline::Emph(map(inner)),
            Inline::Strong(inner) => Inline::Strong(map(inner)),
            Inline::Underline(inner) => Inline::Underline(map(inner)),
            Inline::Strikeout(inner) => Inline::Strikeout(map(inner)),
            Inline::Superscript(inner) => Inline::Superscript(map(inner)),
            Inline::Subscript(inner) => Inline::Subscript(map(inner)),
            Inline::SmallCaps(inner) => Inline::SmallCaps(map(inner)),
            Inline::Mark(inner) => Inline::Mark(map(inner)),
            Inline::Insert(inner) => Inline::Insert(map(inner)),
            Inline::Delete(inner) => Inline::Delete(map(inner)),
            Inline::Span(attr, inner) => Inline::Span(attr.clone(), map(inner)),
            Inline::Link(url, title, link_type, inner) => {
                Inline::Link(url.clone(), title.clone(), *link_type, map(inner))
            }
            Inline::Image(url, title, link_type, inner) => {
                Inline::Image(url.clone(), title.clone(), *link_type, map(inner))
            }
            Inline::Reference(reference) => Inline::Reference(Reference {
                inlines: map(&reference.inlines),
                ..reference.clone()
            }),
            _ => self.clone(),
        }
    }
}

pub(crate) trait TextSink {
    fn push(&mut self, s: &str);
    fn push_raw_html(&mut self, s: &str) {
        self.push(s);
    }
    fn push_glued(&mut self, s: &str) {
        self.push(s);
    }
    fn space(&mut self);
    fn soft_break(&mut self);
    fn line_break(&mut self, marker: &str);
    fn offset(&self) -> usize;
}

impl TextSink for String {
    fn push(&mut self, s: &str) {
        self.push_str(s);
    }
    fn offset(&self) -> usize {
        self.len()
    }
    fn space(&mut self) {
        String::push(self, ' ');
    }
    fn soft_break(&mut self) {
        String::push(self, '\n');
    }
    fn line_break(&mut self, marker: &str) {
        self.push_str(marker);
    }
}

struct Word {
    text: String,
    starts_with_raw_html: bool,
}

enum WrapToken {
    Word(Word),
    Break(String),
}

#[derive(Default)]
pub(crate) struct TokenStream {
    tokens: Vec<WrapToken>,
    current: String,
    current_starts_with_raw_html: bool,
    written: usize,
}

impl TokenStream {
    fn flush(&mut self) {
        if !self.current.is_empty() {
            self.tokens.push(WrapToken::Word(Word {
                text: std::mem::take(&mut self.current),
                starts_with_raw_html: std::mem::take(&mut self.current_starts_with_raw_html),
            }));
        }
    }

    fn finish(mut self) -> Vec<WrapToken> {
        self.flush();
        self.tokens
    }

    #[cfg(feature = "djot")]
    pub(crate) fn wrap(self, width: usize) -> String {
        self.wrap_lines(width, width, false)
    }

    pub(crate) fn wrap_escaping_markers(self, width: usize, first_width: usize) -> String {
        self.wrap_lines(width, first_width, true)
    }

    fn wrap_lines(self, width: usize, first_width: usize, escape_markers: bool) -> String {
        let mut wrapped = String::new();
        let mut buf: Vec<Word> = Vec::new();
        let mut line_width = first_width;
        for token in self.finish() {
            match token {
                WrapToken::Word(word) => buf.push(word),
                WrapToken::Break(separator) => {
                    wrapped.push_str(&greedy_wrap(&buf, width, line_width, escape_markers));
                    wrapped.push_str(&separator);
                    buf.clear();
                    line_width = width;
                }
            }
        }
        wrapped.push_str(&greedy_wrap(&buf, width, line_width, escape_markers));
        wrapped
    }
}

impl TextSink for TokenStream {
    fn push(&mut self, s: &str) {
        self.written += s.len();
        self.current.push_str(s);
    }
    fn push_raw_html(&mut self, s: &str) {
        if self.current.is_empty() {
            self.current_starts_with_raw_html = true;
        }
        self.written += s.len();
        self.current.push_str(s);
    }
    fn push_glued(&mut self, s: &str) {
        if self.current.is_empty()
            && let Some(WrapToken::Word(_)) = self.tokens.last()
            && let Some(WrapToken::Word(word)) = self.tokens.pop()
        {
            self.current = format!("{} ", word.text);
            self.current_starts_with_raw_html = word.starts_with_raw_html;
        }
        self.written += s.len();
        self.current.push_str(s);
    }
    fn space(&mut self) {
        self.written += 1;
        self.flush();
    }
    fn soft_break(&mut self) {
        self.written += 1;
        self.flush();
        self.tokens.push(WrapToken::Break("\n".to_string()));
    }
    fn line_break(&mut self, marker: &str) {
        self.written += marker.len();
        self.flush();
        self.tokens.push(WrapToken::Break(marker.to_string()));
    }
    fn offset(&self) -> usize {
        self.written
    }
}

#[derive(Clone, Copy, PartialEq)]
enum LinePos {
    Start,
    AfterDigits(bool),
    Mid,
}

pub(crate) const FLATTENED_BLOCK: &str = "flattened-block";

#[derive(Clone, Copy, PartialEq)]
enum LineKind {
    First,
    Following,
    Inline,
}

impl LineKind {
    fn after_break(self) -> LineKind {
        match self {
            LineKind::First | LineKind::Following => LineKind::Following,
            LineKind::Inline => LineKind::Inline,
        }
    }
}

pub(crate) fn push_verbatim_lines<S: TextSink>(body: &str, out: &mut S) {
    for (index, line) in body.split('\n').enumerate() {
        if index > 0 {
            out.soft_break();
        }
        out.push(line);
    }
}

#[derive(Clone, Copy)]
struct EscapeCtx<'a> {
    line: LineKind,
    asterisk_pair: bool,
    underscore_pair: bool,
    backtick_pair: bool,
    delimiter: Option<char>,
    link_text: bool,
    footnote_labels: &'a FootnoteLabels,
    markers: Option<Markers<'a>>,
}

const MARKER_PLAN_ROUNDS: usize = 4;

#[derive(Clone, Copy)]
enum Markers<'a> {
    Record(&'a MarkerRecorder),
    Replay(&'a MarkerPlan),
}

#[derive(Default)]
struct MarkerRecorder {
    offsets: RefCell<Vec<usize>>,
}

impl MarkerRecorder {
    fn record(&self, offset: usize) -> bool {
        self.offsets.borrow_mut().push(offset);
        true
    }
}

struct MarkerPlan {
    seen: Cell<usize>,
    kept: Vec<bool>,
}

impl MarkerPlan {
    fn new(kept: Vec<bool>) -> MarkerPlan {
        MarkerPlan {
            seen: Cell::new(0),
            kept,
        }
    }

    fn escapes(&self) -> bool {
        let index = self.seen.replace(self.seen.get() + 1);
        self.kept.get(index).copied().unwrap_or(true)
    }
}

fn without_dropped_escapes(strict: &str, offsets: &[usize], kept: &[bool]) -> (String, Vec<usize>) {
    let mut text = String::with_capacity(strict.len());
    let mut markers = Vec::with_capacity(offsets.len());
    let mut copied = 0;
    for (&offset, &kept) in offsets.iter().zip(kept) {
        let end = if kept { offset + 1 } else { offset };
        text.push_str(&strict[copied..end]);
        markers.push(text.len());
        copied = offset + 1;
    }
    text.push_str(&strict[copied..]);
    (text, markers)
}

#[derive(Default)]
struct MarkerCounts {
    stars: usize,
    unders: usize,
    ticks: usize,
    star_emphasis: bool,
    under_emphasis: bool,
}

impl MarkerCounts {
    fn collect(&mut self, inlines: &[Inline], options: &MarkdownOptions) {
        for inline in inlines {
            match inline {
                Inline::Str(text) => {
                    for b in text.bytes() {
                        match b {
                            b'*' => self.stars += 1,
                            b'_' => self.unders += 1,
                            b'`' => self.ticks += 1,
                            _ => {}
                        }
                    }
                }
                Inline::Emph(_) => self.mark_emphasis(options.formatting.emphasis_token()),
                Inline::Strong(_) => self.mark_emphasis(options.formatting.strong_token()),
                _ => {}
            }
            match inline {
                Inline::Reference(reference) => self.collect(&reference.inlines, options),
                other => {
                    if let Some(children) = other.children() {
                        self.collect(children, options);
                    }
                }
            }
        }
    }

    fn mark_emphasis(&mut self, token: &str) {
        if token.starts_with('*') {
            self.star_emphasis = true;
        } else {
            self.under_emphasis = true;
        }
    }
}

impl<'a> EscapeCtx<'a> {
    fn for_inlines(
        inlines: &[Inline],
        options: &MarkdownOptions,
        line: LineKind,
        footnote_labels: &'a FootnoteLabels,
    ) -> EscapeCtx<'a> {
        let mut counts = MarkerCounts::default();
        counts.collect(inlines, options);
        EscapeCtx {
            line,
            asterisk_pair: counts.stars >= 2 || (counts.stars > 0 && counts.star_emphasis),
            underscore_pair: counts.unders >= 2 || (counts.unders > 0 && counts.under_emphasis),
            backtick_pair: counts.ticks >= 2,
            delimiter: None,
            link_text: false,
            footnote_labels,
            markers: None,
        }
    }

    fn marker_plan(
        self,
        inlines: &Inlines,
        options: &MarkdownOptions,
        pos: LinePos,
    ) -> Option<MarkerPlan> {
        if !self.asterisk_pair && !self.underscore_pair {
            return None;
        }
        let recorder = MarkerRecorder::default();
        let mut strict = String::new();
        render_inlines(
            inlines,
            options,
            &mut strict,
            self.with_markers(Some(Markers::Record(&recorder))),
            pos,
        );
        let offsets = recorder.offsets.into_inner();
        if offsets.is_empty() {
            return None;
        }
        let expected = single_paragraph_events(&strict)?;
        let mut kept = vec![false; offsets.len()];
        for _ in 0..MARKER_PLAN_ROUNDS {
            let (candidate, markers) = without_dropped_escapes(&strict, &offsets, &kept);
            let parsed = markdown_events(&candidate);
            if parsed.events == expected {
                return Some(MarkerPlan::new(kept));
            }
            let paired: Vec<usize> = (0..markers.len())
                .filter(|&index| {
                    !kept[index] && parsed.emphasis_delimiters.contains(&markers[index])
                })
                .collect();
            if paired.is_empty() {
                return None;
            }
            for index in paired {
                kept[index] = true;
            }
        }
        None
    }

    fn with_markers<'b>(self, markers: Option<Markers<'b>>) -> EscapeCtx<'b>
    where
        'a: 'b,
    {
        EscapeCtx { markers, ..self }
    }

    fn escapes_marker(self, offset: usize) -> bool {
        match self.markers {
            None => true,
            Some(Markers::Record(recorder)) => recorder.record(offset),
            Some(Markers::Replay(plan)) => plan.escapes(),
        }
    }

    fn nested(self) -> EscapeCtx<'a> {
        EscapeCtx {
            line: LineKind::Inline,
            ..self
        }
    }

    fn within_delimiter(self, token: &str) -> EscapeCtx<'a> {
        EscapeCtx {
            delimiter: token.chars().next(),
            ..self.nested()
        }
    }

    fn within_link_text(self) -> EscapeCtx<'a> {
        EscapeCtx {
            link_text: true,
            ..self.nested()
        }
    }
}

fn render_block_inlines<S: TextSink>(
    inlines: &Inlines,
    options: &MarkdownOptions,
    labels: &FootnoteLabels,
    out: &mut S,
) {
    let ctx = EscapeCtx::for_inlines(inlines, options, LineKind::First, labels);
    let plan = ctx.marker_plan(inlines, options, LinePos::Start);
    render_inlines(
        inlines,
        options,
        out,
        ctx.with_markers(plan.as_ref().map(Markers::Replay)),
        LinePos::Start,
    );
}

fn following_text(inlines: &[Inline]) -> String {
    let mut text = String::new();
    for inline in inlines {
        match inline {
            Inline::Str(s) => text.push_str(s),
            Inline::Space => text.push(' '),
            _ => break,
        }
    }
    text
}

fn line_until_break(inlines: &[Inline]) -> &[Inline] {
    let end = inlines
        .iter()
        .position(|inline| matches!(inline, Inline::SoftBreak | Inline::LineBreak))
        .unwrap_or(inlines.len());
    &inlines[..end]
}

fn render_inlines<S: TextSink>(
    inlines: &Inlines,
    options: &MarkdownOptions,
    out: &mut S,
    mut ctx: EscapeCtx<'_>,
    mut pos: LinePos,
) {
    if pos == LinePos::Start
        && (starts_with_literal_checkbox(inlines)
            || (ctx.line == LineKind::First && is_thematic_break(line_until_break(inlines))))
    {
        out.push("\\");
    }
    for (index, inline) in inlines.iter().enumerate() {
        pos = render_inline(inline, &inlines[index + 1..], options, out, pos, ctx);
        if matches!(inline, Inline::SoftBreak | Inline::LineBreak) {
            ctx.line = ctx.line.after_break();
        }
    }
}

fn render_inline<S: TextSink>(
    inline: &Inline,
    following: &[Inline],
    options: &MarkdownOptions,
    out: &mut S,
    pos: LinePos,
    ctx: EscapeCtx<'_>,
) -> LinePos {
    match inline {
        Inline::Str(text) => {
            escape_str(text, following, pos, ctx, out);
            if text.is_empty() {
                pos
            } else if pos != LinePos::Mid && text.chars().all(|c| c.is_ascii_digit()) {
                LinePos::AfterDigits(pos != LinePos::Start || is_number_one(text))
            } else {
                LinePos::Mid
            }
        }
        Inline::Space => {
            out.space();
            if pos == LinePos::Start {
                LinePos::Start
            } else {
                LinePos::Mid
            }
        }
        Inline::SoftBreak => {
            out.soft_break();
            LinePos::Start
        }
        Inline::LineBreak => {
            out.line_break(options.formatting.line_break_marker());
            LinePos::Start
        }
        Inline::RawInline(format, body) if format == FLATTENED_BLOCK => {
            push_verbatim_lines(body, out);
            LinePos::Mid
        }
        Inline::RawInline(format, body) if format == "html" => {
            out.push_raw_html(body);
            LinePos::Mid
        }
        Inline::Code(_, body) | Inline::RawInline(_, body) => {
            render_code_span(body, out);
            LinePos::Mid
        }
        Inline::Math(math_type, body) => {
            let delimiter = if *math_type == MathType::DisplayMath {
                "$$"
            } else {
                "$"
            };
            out.push(delimiter);
            out.push(body);
            out.push(delimiter);
            LinePos::Mid
        }
        Inline::Emph(inner) => {
            let t = options.formatting.emphasis_token();
            out.push(t);
            render_inlines(inner, options, out, ctx.within_delimiter(t), LinePos::Mid);
            out.push(t);
            LinePos::Mid
        }
        Inline::Strong(inner) => {
            let t = options.formatting.strong_token();
            out.push(t);
            render_inlines(inner, options, out, ctx.within_delimiter(t), LinePos::Mid);
            out.push(t);
            LinePos::Mid
        }
        Inline::Strikeout(inner) => {
            out.push("~~");
            render_inlines(inner, options, out, ctx.nested(), LinePos::Mid);
            out.push("~~");
            LinePos::Mid
        }
        Inline::Superscript(inner) => {
            out.push("^");
            render_inlines(inner, options, out, ctx.nested(), LinePos::Mid);
            out.push("^");
            LinePos::Mid
        }
        Inline::Subscript(inner) => {
            out.push("~");
            render_inlines(inner, options, out, ctx.nested(), LinePos::Mid);
            out.push("~");
            LinePos::Mid
        }
        Inline::SmallCaps(inner)
        | Inline::Underline(inner)
        | Inline::Mark(inner)
        | Inline::Insert(inner)
        | Inline::Delete(inner) => {
            render_inlines(inner, options, out, ctx.nested(), LinePos::Mid);
            LinePos::Mid
        }
        Inline::Symbol(text) => {
            out.push(":");
            out.push(text);
            out.push(":");
            LinePos::Mid
        }
        Inline::Span(_, inner) => {
            render_inlines(inner, options, out, ctx.nested(), LinePos::Mid);
            LinePos::Mid
        }
        Inline::Link(url, title, link_type, inlines) => {
            if *link_type == LinkType::Markdown && title.is_empty() {
                let inner = inlines_to_markdown(inlines, options);
                if let Some(body) = autolink_body(url, &inner) {
                    out.push("<");
                    out.push(body);
                    out.push(">");
                    return LinePos::Mid;
                }
            }
            emit_link(url, title, *link_type, inlines, options, out, ctx);
            LinePos::Mid
        }
        Inline::Reference(reference) => {
            let url = match reference.reference_type {
                ReferenceType::Regular => document_url(
                    &reference.target.unresolved_url(),
                    &options.refs_extension,
                    Format::Markdown,
                ),
                _ => reference.target.unresolved_url(),
            };
            emit_link(
                &url,
                "",
                reference.reference_type.to_link_type(),
                &reference.inlines,
                options,
                out,
                ctx,
            );
            for comment in &reference.comments {
                out.push(" ");
                emit_comment(comment, out);
            }
            LinePos::Mid
        }
        Inline::Comment(text) => {
            emit_comment(text, out);
            LinePos::Mid
        }
        Inline::FootnoteReference(label) => {
            out.push_glued(&format!("[^{}]", label));
            LinePos::Mid
        }
        Inline::Image(url, title, link_type, alt) => {
            emit_image(url, title, *link_type, alt, options, out, ctx);
            LinePos::Mid
        }
    }
}

fn emit_comment<S: TextSink>(text: &str, out: &mut S) {
    out.push_raw_html("<!--");
    out.push(text);
    out.push("-->");
}

pub fn is_comment(inline: &Inline) -> bool {
    matches!(inline, Inline::Comment(_))
}

const COMMENT_PLACEHOLDER_BASE: u32 = 0xF0000;
const COMMENT_PLACEHOLDER_LAST: u32 = 0xFFFFD;

pub(crate) fn is_comment_placeholder(ch: char) -> bool {
    (COMMENT_PLACEHOLDER_BASE..=COMMENT_PLACEHOLDER_LAST).contains(&(ch as u32))
}

pub(crate) fn comments_to_placeholders(inlines: &Inlines, comments: &mut Vec<String>) -> Inlines {
    inlines
        .iter()
        .map(|inline| match inline {
            Inline::Comment(text) => {
                let index = comments.len() as u32;
                comments.push(text.clone());
                char::from_u32(COMMENT_PLACEHOLDER_BASE + index)
                    .filter(|ch| is_comment_placeholder(*ch))
                    .map(|ch| Inline::Str(ch.to_string()))
                    .unwrap_or_else(|| inline.clone())
            }
            _ => map_nested_inlines(inline, &mut |inner| {
                comments_to_placeholders(inner, comments)
            }),
        })
        .collect()
}

pub(crate) fn placeholders_to_comments(inlines: &Inlines, comments: &[String]) -> Inlines {
    let mut out = Vec::new();
    for inline in inlines {
        match inline {
            Inline::Str(text) if text.chars().any(is_comment_placeholder) => {
                let mut current = String::new();
                for ch in text.chars() {
                    let comment = is_comment_placeholder(ch)
                        .then(|| comments.get((ch as u32 - COMMENT_PLACEHOLDER_BASE) as usize))
                        .flatten();
                    match comment {
                        Some(comment) => {
                            if !current.is_empty() {
                                out.push(Inline::Str(std::mem::take(&mut current)));
                            }
                            out.push(Inline::Comment(comment.clone()));
                        }
                        None => current.push(ch),
                    }
                }
                if !current.is_empty() {
                    out.push(Inline::Str(current));
                }
            }
            _ => out.push(map_nested_inlines(inline, &mut |inner| {
                placeholders_to_comments(inner, comments)
            })),
        }
    }
    out
}

fn map_nested_inlines(inline: &Inline, map: &mut dyn FnMut(&Inlines) -> Inlines) -> Inline {
    match inline {
        Inline::Emph(inner) => Inline::Emph(map(inner)),
        Inline::Strong(inner) => Inline::Strong(map(inner)),
        Inline::Underline(inner) => Inline::Underline(map(inner)),
        Inline::Strikeout(inner) => Inline::Strikeout(map(inner)),
        Inline::Superscript(inner) => Inline::Superscript(map(inner)),
        Inline::Subscript(inner) => Inline::Subscript(map(inner)),
        Inline::SmallCaps(inner) => Inline::SmallCaps(map(inner)),
        Inline::Mark(inner) => Inline::Mark(map(inner)),
        Inline::Insert(inner) => Inline::Insert(map(inner)),
        Inline::Delete(inner) => Inline::Delete(map(inner)),
        Inline::Span(attr, inner) => Inline::Span(attr.clone(), map(inner)),
        Inline::Link(url, title, link_type, inner) => {
            Inline::Link(url.clone(), title.clone(), *link_type, map(inner))
        }
        Inline::Image(url, title, link_type, inner) => {
            Inline::Image(url.clone(), title.clone(), *link_type, map(inner))
        }
        Inline::Reference(reference) => Inline::Reference(Reference {
            inlines: map(&reference.inlines),
            ..reference.clone()
        }),
        _ => inline.clone(),
    }
}

pub fn without_comments(inlines: &Inlines) -> Inlines {
    let mut out: Inlines = Vec::new();
    let mut after_comment = false;
    for inline in inlines {
        if is_comment(inline) {
            after_comment = true;
            continue;
        }
        let mut inline = strip_nested_comments(inline);
        if after_comment && out.last().is_none_or(ends_with_space) {
            inline = trim_leading_space(inline);
            if is_empty_text(&inline) {
                continue;
            }
        }
        after_comment = false;
        out.push(inline);
    }
    if after_comment {
        trim_trailing_space(&mut out);
    }
    out
}

fn ends_with_space(inline: &Inline) -> bool {
    match inline {
        Inline::Space => true,
        Inline::Str(text) => text.ends_with(char::is_whitespace),
        _ => false,
    }
}

fn trim_leading_space(inline: Inline) -> Inline {
    match inline {
        Inline::Space => Inline::Str(String::new()),
        Inline::Str(text) => Inline::Str(text.trim_start().to_string()),
        other => other,
    }
}

fn is_empty_text(inline: &Inline) -> bool {
    matches!(inline, Inline::Str(text) if text.is_empty())
}

fn trim_trailing_space(inlines: &mut Inlines) {
    while let Some(last) = inlines.last_mut() {
        match last {
            Inline::Space => {
                inlines.pop();
            }
            Inline::Str(text) => {
                let trimmed = text.trim_end().to_string();
                if trimmed.is_empty() {
                    inlines.pop();
                } else {
                    *text = trimmed;
                    return;
                }
            }
            _ => return,
        }
    }
}

fn strip_nested_comments(inline: &Inline) -> Inline {
    match inline {
        Inline::Emph(inner) => Inline::Emph(without_comments(inner)),
        Inline::Strong(inner) => Inline::Strong(without_comments(inner)),
        Inline::Underline(inner) => Inline::Underline(without_comments(inner)),
        Inline::Strikeout(inner) => Inline::Strikeout(without_comments(inner)),
        Inline::Superscript(inner) => Inline::Superscript(without_comments(inner)),
        Inline::Subscript(inner) => Inline::Subscript(without_comments(inner)),
        Inline::SmallCaps(inner) => Inline::SmallCaps(without_comments(inner)),
        Inline::Mark(inner) => Inline::Mark(without_comments(inner)),
        Inline::Insert(inner) => Inline::Insert(without_comments(inner)),
        Inline::Delete(inner) => Inline::Delete(without_comments(inner)),
        Inline::Span(attr, inner) => Inline::Span(attr.clone(), without_comments(inner)),
        Inline::Link(url, title, link_type, inner) => Inline::Link(
            url.clone(),
            title.clone(),
            *link_type,
            without_comments(inner),
        ),
        Inline::Image(url, title, link_type, inner) => Inline::Image(
            url.clone(),
            title.clone(),
            *link_type,
            without_comments(inner),
        ),
        Inline::Reference(reference) => Inline::Reference(Reference {
            inlines: without_comments(&reference.inlines),
            comments: Vec::new(),
            ..reference.clone()
        }),
        _ => inline.clone(),
    }
}

pub fn collect_comments(inlines: &Inlines) -> Vec<String> {
    let mut comments = Vec::new();
    for inline in inlines {
        match inline {
            Inline::Comment(text) => comments.push(text.clone()),
            Inline::Reference(reference) => comments.extend(reference.comments.iter().cloned()),
            other => {
                if let Some(children) = other.children() {
                    comments.extend(collect_comments(children));
                }
            }
        }
    }
    comments
}

fn render_code_span<S: TextSink>(body: &str, out: &mut S) {
    let mut max_run = 0;
    let mut run = 0;
    for ch in body.chars() {
        if ch == '`' {
            run += 1;
            max_run = max_run.max(run);
        } else {
            run = 0;
        }
    }
    let fence = "`".repeat(max_run + 1);
    let padded = body.starts_with('`')
        || body.ends_with('`')
        || (body.starts_with(' ') && body.ends_with(' ') && !body.trim_matches(' ').is_empty());
    out.push(&fence);
    if padded {
        out.push(" ");
    }
    out.push(body);
    if padded {
        out.push(" ");
    }
    out.push(&fence);
}

fn escape_str<S: TextSink>(
    text: &str,
    following: &[Inline],
    pos: LinePos,
    ctx: EscapeCtx<'_>,
    out: &mut S,
) {
    let line_start = pos == LinePos::Start;
    let ordered_rules = ctx.line != LineKind::Inline;
    let block_start = line_start && ordered_rules;
    let needs_scan = block_start
        || (ordered_rules && matches!(pos, LinePos::AfterDigits(_)))
        || text.bytes().any(|b| {
            matches!(
                b,
                b'\\' | b'*' | b'_' | b'[' | b']' | b'`' | b'<' | b'&' | b'!'
            ) || (line_start && ordered_rules && matches!(b, b'.' | b')'))
        });
    if !needs_scan {
        out.push(text);
        return;
    }
    let chars: Vec<char> = text.chars().collect();
    let following_char = match following.first() {
        Some(Inline::Str(s)) => s.chars().next(),
        Some(Inline::Space) => Some(' '),
        Some(Inline::Link(..)) => Some('['),
        _ => None,
    };
    let line_is_underline =
        ctx.line == LineKind::Following && chars.iter().all(|c| matches!(c, '-' | '=' | ':' | '|'));
    let mut result = String::with_capacity(text.len());
    for (i, &ch) in chars.iter().enumerate() {
        let next = chars.get(i + 1).copied().or(following_char);
        let prev = if i > 0 { Some(chars[i - 1]) } else { None };
        let trailing_marker_space = next.is_none_or(|c| c == ' ' || c == '\t');
        let lead = block_start && i == 0;
        let escape = match ch {
            '\\' => true,
            '[' | ']' if ctx.link_text => true,
            c if ctx.delimiter == Some(c) => true,
            '-' | '=' | ':' | '|' if lead && line_is_underline => true,
            '*' if lead && trailing_marker_space => true,
            '*' => ctx.asterisk_pair && ctx.escapes_marker(out.offset() + result.len()),
            '_' if ctx.underscore_pair => {
                let between_alnum = prev.is_some_and(|c| c.is_alphanumeric())
                    && next.is_some_and(|c| c.is_alphanumeric());
                !between_alnum && ctx.escapes_marker(out.offset() + result.len())
            }
            '<' => {
                let mut ahead: String = chars[i + 1..].iter().collect();
                ahead.push_str(&following_text(following));
                opens_raw_html(&ahead) || opens_autolink(&ahead)
            }
            '&' => {
                let mut ahead: String = chars[i + 1..].iter().collect();
                ahead.push_str(&following_text(following));
                starts_with_entity(&ahead)
            }
            '!' => next == Some('['),
            ']' => chars.get(i + 1) == Some(&'('),
            '[' => {
                next == Some('[')
                    || (!chars[i + 1..].contains(&']') && closes_across_runs(following))
                    || footnote_marker_ahead(
                        &chars[i..],
                        following,
                        line_start && ordered_rules,
                        ctx,
                    )
            }
            '`' => ctx.backtick_pair,
            '#' if lead => {
                let hashes = chars.iter().take_while(|&&c| c == '#').count();
                hashes <= 6 && chars.get(hashes).is_none_or(|&c| c == ' ' || c == '\t')
            }
            '>' if lead => true,
            '~' if lead => chars.iter().take_while(|&&c| c == '~').count() >= 3,
            '-' | '+' if lead => trailing_marker_space,
            '.' | ')' if ordered_rules => {
                let first_line = ctx.line == LineKind::First;
                trailing_marker_space
                    && match pos {
                        LinePos::AfterDigits(one) if i == 0 => first_line || one,
                        LinePos::Start
                            if i > 0 && chars[..i].iter().all(|c| c.is_ascii_digit()) =>
                        {
                            first_line || is_number_one(&chars[..i].iter().collect::<String>())
                        }
                        _ => false,
                    }
            }
            _ => false,
        };
        if escape {
            result.push('\\');
        }
        result.push(ch);
    }
    out.push(&result);
}

fn footnote_marker_ahead(
    chars: &[char],
    following: &[Inline],
    line_start: bool,
    ctx: EscapeCtx<'_>,
) -> bool {
    let mut ahead: String = chars.iter().collect();
    ahead.push_str(&following_text(following));
    let Some(label) = footnote_marker_label(&ahead) else {
        return false;
    };
    let definition = ahead[label.len() + 3..].starts_with(':');
    (line_start && definition) || ctx.footnote_labels.contains(&footnote_label_key(label))
}

fn footnote_marker_label(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("[^")?;
    let end = rest.find(']')?;
    let label = &rest[..end];
    (!label.is_empty() && !label.contains('[')).then_some(label)
}

fn starts_with_literal_checkbox(inlines: &Inlines) -> bool {
    if let Some(Inline::Str(first)) = inlines.first()
        && (first == "[x] " || first == "[X] " || first == "[ ] ")
    {
        return false;
    }
    let mut prefix = String::new();
    for inline in inlines {
        match inline {
            Inline::Str(text) => prefix.push_str(text),
            Inline::Space => prefix.push(' '),
            _ => break,
        }
        if prefix.len() >= 4 {
            break;
        }
    }
    prefix.starts_with("[x] ") || prefix.starts_with("[X] ") || prefix.starts_with("[ ] ")
}

fn is_thematic_break(inlines: &[Inline]) -> bool {
    let mut iter = inlines.iter();
    let dashes = match iter.next() {
        Some(Inline::Str(text)) if !text.is_empty() && text.bytes().all(|b| b == b'-') => {
            text.len()
        }
        _ => return false,
    };
    dashes >= 3 && iter.all(|inline| matches!(inline, Inline::Space))
}

fn emit_link<S: TextSink>(
    url: &str,
    title: &str,
    link_type: LinkType,
    inlines: &Inlines,
    options: &MarkdownOptions,
    out: &mut S,
    ctx: EscapeCtx<'_>,
) {
    match link_type {
        LinkType::WikiLinkPiped => {
            let inner_text = inlines_to_markdown(inlines, options);
            out.push("[[");
            out.push(url);
            out.push("|");
            out.push(&inner_text);
            out.push("]]");
        }
        LinkType::WikiLink => {
            out.push("[[");
            out.push(url);
            out.push("]]");
        }
        LinkType::Markdown => {
            out.push("[");
            render_inlines(inlines, options, out, ctx.within_link_text(), LinePos::Mid);
            out.push("](");
            out.push(&link_destination(url));
            push_link_title(title, out);
            out.push(")");
        }
    }
}

fn emit_image<S: TextSink>(
    url: &str,
    title: &str,
    link_type: LinkType,
    alt: &Inlines,
    options: &MarkdownOptions,
    out: &mut S,
    ctx: EscapeCtx<'_>,
) {
    match link_type {
        LinkType::WikiLinkPiped => {
            out.push("![[");
            out.push(url);
            out.push("|");
            out.push(&inlines_to_markdown(alt, options));
            out.push("]]");
        }
        LinkType::WikiLink => {
            out.push("![[");
            out.push(url);
            out.push("]]");
        }
        LinkType::Markdown => {
            out.push("![");
            render_inlines(alt, options, out, ctx.within_link_text(), LinePos::Mid);
            out.push("](");
            out.push(&link_destination(url));
            push_link_title(title, out);
            out.push(")");
        }
    }
}

fn push_link_title<S: TextSink>(title: &str, out: &mut S) {
    if title.is_empty() {
        return;
    }
    out.push(" \"");
    out.push(&title.replace('\\', "\\\\").replace('"', "\\\""));
    out.push("\"");
}

fn link_destination(url: &str) -> String {
    if needs_angle_brackets(url) {
        format!("<{}>", url.replace('<', "\\<").replace('>', "\\>"))
    } else {
        url.to_string()
    }
}

fn needs_angle_brackets(url: &str) -> bool {
    if url.starts_with('<') {
        return true;
    }
    let mut depth: i32 = 0;
    for ch in url.chars() {
        match ch {
            ' ' | '\t' => return true,
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return true;
                }
            }
            _ => {}
        }
    }
    depth != 0
}

pub(crate) fn text_to_inlines(text: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    split_text_words(text, &mut out);
    out
}

pub(crate) fn wrap_inlines(
    inlines: &Inlines,
    options: &MarkdownOptions,
    indent: usize,
    first_line_offset: usize,
    labels: &FootnoteLabels,
) -> String {
    let Some(width) = options.formatting.wrap_column() else {
        let mut out = String::new();
        render_block_inlines(inlines, options, labels, &mut out);
        return out;
    };
    let effective = width.saturating_sub(indent).max(20);
    let first_width = width.saturating_sub(indent + first_line_offset).max(20);
    let mut stream = TokenStream::default();
    render_block_inlines(inlines, options, labels, &mut stream);
    stream.wrap_escaping_markers(effective, first_width)
}

fn greedy_wrap(words: &[Word], width: usize, first_width: usize, escape_markers: bool) -> String {
    let mut lines: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut current_width = 0;
    for word in words {
        let token = word.text.as_str();
        let token_width = token.chars().count();
        if current.is_empty() {
            current.push(token);
            current_width = token_width;
        } else if word.starts_with_raw_html
            || current_width + 1 + token_width <= if lines.is_empty() { first_width } else { width }
        {
            current.push(token);
            current_width += 1 + token_width;
        } else {
            lines.push(std::mem::take(&mut current));
            current.push(token);
            current_width = token_width;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if escape_markers && index > 0 {
                join_escaping_line_start(line)
            } else {
                line.join(" ")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn join_escaping_line_start(line: &[&str]) -> String {
    let mut out = escaped_line_start(line).unwrap_or_else(|| line[0].to_string());
    for token in &line[1..] {
        out.push(' ');
        out.push_str(token);
    }
    out
}

fn escaped_line_start(line: &[&str]) -> Option<String> {
    let token = line[0];
    let bytes = token.as_bytes();
    let first = *bytes.first()?;
    let bullet = matches!(bytes, [b'-'] | [b'+'] | [b'*']);
    let quote = first == b'>';
    let heading = bytes.len() <= 6 && bytes.iter().all(|b| *b == b'#');
    let underline =
        line.len() == 1 && (bytes.iter().all(|b| *b == b'-') || bytes.iter().all(|b| *b == b'='));
    let footnote =
        footnote_marker_label(token).is_some_and(|label| token[label.len() + 3..].starts_with(':'));
    if bullet
        || quote
        || heading
        || underline
        || footnote
        || is_rule_line(line)
        || starts_html_block(token)
    {
        return Some(format!("\\{token}"));
    }
    if let Some(run) = code_fence_run(line) {
        let (fence, rest) = token.split_at(run);
        let escaped = fence.chars().flat_map(|c| ['\\', c]).collect::<String>();
        return Some(format!("{escaped}{rest}"));
    }
    if let Some((marker, digits)) = bytes.split_last()
        && matches!(marker, b'.' | b')')
        && !digits.is_empty()
        && digits.iter().all(u8::is_ascii_digit)
        && is_number_one(&token[..token.len() - 1])
    {
        return Some(format!(
            "{}\\{}",
            &token[..token.len() - 1],
            &token[token.len() - 1..]
        ));
    }
    None
}

fn is_rule_line(line: &[&str]) -> bool {
    let mut chars = line.iter().flat_map(|token| token.chars());
    let Some(first) = chars.next() else {
        return false;
    };
    matches!(first, '-' | '*' | '_') && chars.clone().all(|c| c == first) && chars.count() >= 2
}

fn is_number_one(digits: &str) -> bool {
    digits.parse::<u64>() == Ok(1)
}

fn starts_html_block(token: &str) -> bool {
    let Some(rest) = token.strip_prefix('<') else {
        return false;
    };
    if rest.starts_with('!') || rest.starts_with('?') {
        return true;
    }
    let name = rest.strip_prefix('/').unwrap_or(rest);
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return false;
    }
    let tail = name.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '-');
    tail.is_empty() || tail.starts_with(['>', '/']) || tail.starts_with(char::is_whitespace)
}

fn closes_across_runs(following: &[Inline]) -> bool {
    for (index, inline) in following.iter().enumerate() {
        match inline {
            Inline::Str(text) => {
                if let Some(close) = text.find(']') {
                    return close + 1 == text.len()
                        && matches!(following.get(index + 1), Some(Inline::Str(next)) if next.starts_with('('));
                }
            }
            Inline::Space => {}
            _ => return false,
        }
    }
    false
}

fn opens_autolink(rest: &str) -> bool {
    let Some(end) = rest.find('>') else {
        return false;
    };
    let body = &rest[..end];
    if body.is_empty() || body.contains(|c: char| c.is_ascii_whitespace() || c == '<') {
        return false;
    }
    if let Some((scheme, _)) = body.split_once(':') {
        let mut scheme_chars = scheme.chars();
        if (2..=32).contains(&scheme.len())
            && scheme_chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && scheme_chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
        {
            return true;
        }
    }
    body.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !domain.is_empty() && !domain.contains('@')
    })
}

fn starts_with_entity(rest: &str) -> bool {
    let Some(end) = rest.find(';') else {
        return false;
    };
    let name = &rest[..end];
    if let Some(number) = name.strip_prefix('#') {
        return match number.strip_prefix(['x', 'X']) {
            Some(hex) => (1..=6).contains(&hex.len()) && hex.chars().all(|c| c.is_ascii_hexdigit()),
            None => (1..=7).contains(&number.len()) && number.chars().all(|c| c.is_ascii_digit()),
        };
    }
    (2..=32).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

fn opens_raw_html(rest: &str) -> bool {
    if rest.starts_with("!--") || rest.starts_with('?') || rest.starts_with("![CDATA[") {
        return true;
    }
    if rest
        .strip_prefix('!')
        .is_some_and(|declaration| declaration.starts_with(|c: char| c.is_ascii_alphabetic()))
    {
        return true;
    }
    let (closing, name) = match rest.strip_prefix('/') {
        Some(name) => (true, name),
        None => (false, rest),
    };
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return false;
    }
    let tail = name.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '-');
    if closing {
        return tail.trim_start().starts_with('>');
    }
    tail.starts_with('>')
        || tail.starts_with("/>")
        || (tail.starts_with(char::is_whitespace) && tail.contains('>'))
}

fn code_fence_run(line: &[&str]) -> Option<usize> {
    let token = line[0];
    let fence = *token.as_bytes().first()?;
    if !matches!(fence, b'`' | b'~') {
        return None;
    }
    let run = token.bytes().take_while(|b| *b == fence).count();
    if run < 3 {
        return None;
    }
    if fence == b'`'
        && (token[run..].contains('`') || line[1..].iter().any(|rest| rest.contains('`')))
    {
        return None;
    }
    Some(run)
}

pub fn detect_and_strip_checkbox(inlines: &Inlines) -> (Option<bool>, Inlines) {
    if let Some(Inline::Str(first)) = inlines.first() {
        for (prefix, checked) in [("[x] ", true), ("[X] ", true), ("[ ] ", false)] {
            if let Some(rest) = first.strip_prefix(prefix) {
                let mut stripped = Vec::new();
                if !rest.is_empty() {
                    stripped.push(Inline::Str(rest.to_string()));
                }
                stripped.extend(inlines[1..].iter().cloned());
                return (Some(checked), stripped);
            }
        }
    }

    let is_open = matches!(&inlines.first(), Some(Inline::Str(s)) if s == "[");
    let is_close = matches!(inlines.get(2), Some(Inline::Str(s)) if s == "]");
    let trailing_space = matches!(inlines.get(3), Some(Inline::Space));

    if inlines.len() >= 4 && is_open && is_close && trailing_space {
        match &inlines[1] {
            Inline::Str(mark) if mark == "x" || mark == "X" => {
                return (Some(true), inlines[4..].to_vec());
            }
            Inline::Space => {
                return (Some(false), inlines[4..].to_vec());
            }
            _ => {}
        }
    }
    (None, inlines.clone())
}

pub fn prepend_checkbox(checked: Option<bool>, inlines: Inlines) -> Inlines {
    match checked {
        Some(true) => {
            let mut result = vec![Inline::Str("[x] ".to_string())];
            result.extend(inlines);
            result
        }
        Some(false) => {
            let mut result = vec![Inline::Str("[ ] ".to_string())];
            result.extend(inlines);
            result
        }
        None => inlines,
    }
}

pub fn to_plain_text(content: &Inlines) -> String {
    content
        .iter()
        .map(|i| i.plain_text())
        .collect::<Vec<String>>()
        .join("")
}

pub fn inlines_to_markdown(content: &Inlines, options: &MarkdownOptions) -> String {
    inlines_to_markdown_with_labels(content, options, &FootnoteLabels::default())
}

pub(crate) fn block_inlines_to_markdown(
    content: &Inlines,
    options: &MarkdownOptions,
    labels: &FootnoteLabels,
) -> String {
    let mut out = String::new();
    render_block_inlines(content, options, labels, &mut out);
    out
}

pub(crate) fn inlines_to_markdown_with_labels(
    content: &Inlines,
    options: &MarkdownOptions,
    labels: &FootnoteLabels,
) -> String {
    let mut out = String::new();
    let ctx = EscapeCtx::for_inlines(content, options, LineKind::Inline, labels);
    let plan = ctx.marker_plan(content, options, LinePos::Mid);
    render_inlines(
        content,
        options,
        &mut out,
        ctx.with_markers(plan.as_ref().map(Markers::Replay)),
        LinePos::Mid,
    );
    out
}

pub fn to_graph_inlines(content: &DocumentInlines, relative_to: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    for inline in content {
        match inline {
            DocumentInline::Str(text) => split_text_words(text, &mut out),
            other => out.push(other.to_graph_inline(relative_to)),
        }
    }
    out
}

fn split_text_words(text: &str, out: &mut Vec<Inline>) {
    let mut text = text;
    if let Some(rest) = text.strip_prefix('[') {
        let ws_len: usize = rest
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .map(|c| c.len_utf8())
            .sum();
        if ws_len > 0 {
            out.push(Inline::Str(text[..1 + ws_len].to_string()));
            text = &text[1 + ws_len..];
        }
    }
    let mut word_start: Option<usize> = None;
    let mut in_ws = false;
    let mut ws_has_newline = false;
    for (i, ch) in text.char_indices() {
        if matches!(ch, ' ' | '\t' | '\n' | '\r') {
            if let Some(start) = word_start.take() {
                out.push(Inline::Str(text[start..i].to_string()));
            }
            if !in_ws {
                in_ws = true;
                ws_has_newline = false;
            }
            if ch == '\n' {
                ws_has_newline = true;
            }
        } else {
            if in_ws {
                in_ws = false;
                out.push(if ws_has_newline {
                    Inline::SoftBreak
                } else {
                    Inline::Space
                });
            }
            if word_start.is_none() {
                word_start = Some(i);
            }
        }
    }
    if let Some(start) = word_start {
        out.push(Inline::Str(text[start..].to_string()));
    } else if in_ws {
        out.push(if ws_has_newline {
            Inline::SoftBreak
        } else {
            Inline::Space
        });
    }
}

pub(crate) fn encode_inlines(inlines: &Inlines) -> Box<[u8]> {
    postcard::to_allocvec(inlines)
        .expect("inlines serialize")
        .into_boxed_slice()
}

pub(crate) fn decode_inlines(bytes: &[u8]) -> Inlines {
    postcard::from_bytes(bytes).expect("inlines deserialize")
}

#[cfg(test)]
mod test {
    use super::{Attributes, Inline, Inlines, decode_inlines, encode_inlines, inlines_to_markdown};
    use crate::model::Key;
    use crate::model::config::MarkdownOptions;
    use crate::model::document::{LinkType, MathType};
    use crate::model::reference::{Reference, ReferenceType, Target};

    fn round_trip(inlines: &Inlines) -> Inlines {
        decode_inlines(&encode_inlines(inlines))
    }

    fn words() -> Inlines {
        vec![
            Inline::Str("first".to_string()),
            Inline::Space,
            Inline::Str("second".to_string()),
        ]
    }

    fn reference(target: Target, reference_type: ReferenceType) -> Inline {
        Inline::Reference(Reference {
            target,
            inlines: words(),
            reference_type,
            display_url: Some("display".to_string()),
            comments: Vec::new(),
        })
    }

    #[test]
    fn round_trip_every_variant() {
        let inlines = vec![
            Inline::Code(None, "code".to_string()),
            Inline::Code(Some("lang".to_string()), "code".to_string()),
            Inline::Emph(words()),
            Inline::Image(
                "url".to_string(),
                "title".to_string(),
                LinkType::Markdown,
                words(),
            ),
            Inline::LineBreak,
            Inline::Link(
                "url".to_string(),
                "title".to_string(),
                LinkType::Markdown,
                words(),
            ),
            Inline::Link(
                "url".to_string(),
                String::new(),
                LinkType::WikiLink,
                words(),
            ),
            Inline::Link(
                "url".to_string(),
                String::new(),
                LinkType::WikiLinkPiped,
                words(),
            ),
            reference(
                Target::Path {
                    key: Key::name("key"),
                    fragment: None,
                },
                ReferenceType::Regular,
            ),
            reference(
                Target::Path {
                    key: Key::name("dir/key"),
                    fragment: Some("fragment".to_string()),
                },
                ReferenceType::Regular,
            ),
            reference(Target::name("key"), ReferenceType::WikiLink),
            reference(Target::name("key"), ReferenceType::WikiLinkPiped),
            Inline::Math(MathType::InlineMath, "x".to_string()),
            Inline::Math(MathType::DisplayMath, "y".to_string()),
            Inline::RawInline("html".to_string(), "<br>".to_string()),
            Inline::SmallCaps(words()),
            Inline::SoftBreak,
            Inline::Space,
            Inline::Str("text".to_string()),
            Inline::Strikeout(words()),
            Inline::Strong(vec![Inline::Emph(words())]),
            Inline::Subscript(words()),
            Inline::Superscript(words()),
            Inline::Underline(words()),
            Inline::Mark(words()),
            Inline::Insert(words()),
            Inline::Delete(words()),
            Inline::Symbol("symbol".to_string()),
            Inline::Span(Attributes::default(), words()),
            Inline::Span(
                Attributes {
                    id: "id".to_string(),
                    classes: vec!["first".to_string(), "second".to_string()],
                    pairs: vec![("name".to_string(), "value".to_string())],
                },
                words(),
            ),
        ];

        assert_eq!(round_trip(&inlines), inlines);
    }

    #[test]
    fn round_trip_exact_key() {
        let inlines = vec![reference(
            Target::Path {
                key: Key::from_stripped("notes.md"),
                fragment: None,
            },
            ReferenceType::Regular,
        )];

        let decoded = round_trip(&inlines);

        assert_eq!(decoded, inlines);
        let Inline::Reference(decoded_reference) = &decoded[0] else {
            panic!("expected reference");
        };
        assert_eq!(
            decoded_reference.target.path_key().map(|key| key.as_str()),
            Some("notes.md")
        );
    }

    #[test]
    fn math_is_written_with_closing_delimiters() {
        let inlines = vec![
            Inline::Math(MathType::InlineMath, "x".to_string()),
            Inline::Space,
            Inline::Math(MathType::DisplayMath, "y".to_string()),
        ];
        assert_eq!(
            "$x$ $$y$$",
            inlines_to_markdown(&inlines, &MarkdownOptions::default())
        );
    }
}
