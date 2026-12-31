//! Parses Rust source and produces its expanded transcription as per-line spans.
//!
//! Author: David M. Anderson
//! Built with AI assistance (Claude, Anthropic)

#![forbid(unsafe_code)]

mod category;
mod config;
mod fold;
mod glossary;
mod highlight;
mod role;
mod spacing;
mod walk;

use std::ops::Range;

use ra_ap_syntax::SourceFile;

pub use category::{Category, UnknownCategory};
pub use config::{Config, ConfigError, WindowLayout};
pub use fold::{Fold, folds};
pub use glossary::{Glossary, GlossaryEntry, GlossaryError};
pub use highlight::HighlightClass;
pub use role::{Role, UnknownRole};

/// The Rust edition to parse with. The edition changes which words lex as keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edition {
    E2015,
    E2018,
    #[default]
    E2021,
    E2024,
}

impl Edition {
    fn to_ra(self) -> ra_ap_syntax::Edition {
        match self {
            Edition::E2015 => ra_ap_syntax::Edition::Edition2015,
            Edition::E2018 => ra_ap_syntax::Edition::Edition2018,
            Edition::E2021 => ra_ap_syntax::Edition::Edition2021,
            Edition::E2024 => ra_ap_syntax::Edition::Edition2024,
        }
    }
}

/// One piece of a source line: a token, the part of a multi-line token on this line, or
/// a space inserted between words, whose `original` is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// Exact source text. Never contains a line ending.
    pub original: String,
    /// The expansion, or the same text as `original`.
    pub rendered: String,
    /// The original token's class; an expansion keeps it, so both sides share a color.
    pub class: HighlightClass,
    /// Set when the token has a glossary role.
    pub role: Option<Role>,
    /// Byte offsets of `original` in the input.
    pub source_range: Range<usize>,
}

/// One source line. Concatenating every span's `original` and then `ending`
/// reproduces the source line byte-for-byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub spans: Vec<Span>,
    /// `"\n"`, `"\r\n"`, or `""` for a last line without a line ending.
    pub ending: String,
}

impl Line {
    /// Whether the transcription differs from the source anywhere on the line.
    pub fn is_changed(&self) -> bool {
        self.spans.iter().any(|span| span.rendered != span.original)
    }
}

/// Transcribes `source` into one `Line` per source line, matching `str::lines`:
/// a trailing line ending does not start an extra empty line.
pub fn transcribe(source: &str, edition: Edition, glossary: &Glossary) -> Vec<Line> {
    let edition = edition.to_ra();
    let parse = SourceFile::parse(source, edition);
    let mut lines = Vec::new();
    let mut spans = Vec::new();

    for (token, mut offset) in walk::tokens(&parse.syntax_node(), edition) {
        let class = highlight::classify(&token, edition);
        let classified = role::classify(&token);
        let mut role = classified.as_ref().map(|classified| classified.role);
        let name = classified
            .as_ref()
            .and_then(|classified| classified.name.as_deref());
        let mut expansion = role.and_then(|role| glossary.expand(token.text(), role, name));
        // A role that adds to another reads as that one when the glossary has no entry
        // for it, as when its category is switched off.
        if expansion.is_none()
            && let Some(fallback) = classified
                .as_ref()
                .and_then(|classified| classified.fallback)
        {
            role = Some(fallback);
            expansion = glossary.expand(token.text(), fallback, None);
        }
        // A token the glossary has no entry for has no role to show.
        let role = role.filter(|_| expansion.is_some());
        for piece in token.text().split_inclusive('\n') {
            let (text, ending) = split_line_ending(piece);
            if !text.is_empty() {
                spans.push(Span {
                    original: text.to_string(),
                    rendered: expansion.clone().unwrap_or_else(|| text.to_string()),
                    class,
                    role,
                    source_range: offset..offset + text.len(),
                });
            }
            if !ending.is_empty() {
                lines.push(finish_line(std::mem::take(&mut spans), ending));
            }
            offset += piece.len();
        }
    }
    if !spans.is_empty() {
        lines.push(Line {
            spans,
            ending: String::new(),
        });
    }
    for line in &mut lines {
        spacing::insert_spaces(&mut line.spans);
    }
    lines
}

/// A line comment's token stops at `\n`, so in CRLF source its `\r` arrives on the
/// comment rather than with the newline. Moves it back into the line ending.
fn finish_line(mut spans: Vec<Span>, ending: &str) -> Line {
    if ending == "\n"
        && let Some(last) = spans.last_mut()
        && last.original.ends_with('\r')
    {
        last.original.pop();
        last.rendered.pop();
        last.source_range.end -= 1;
        if last.original.is_empty() {
            spans.pop();
        }
        return Line {
            spans,
            ending: "\r\n".to_string(),
        };
    }
    Line {
        spans,
        ending: ending.to_string(),
    }
}

fn split_line_ending(piece: &str) -> (&str, &str) {
    if let Some(text) = piece.strip_suffix("\r\n") {
        (text, "\r\n")
    } else if let Some(text) = piece.strip_suffix('\n') {
        (text, "\n")
    } else {
        (piece, "")
    }
}
