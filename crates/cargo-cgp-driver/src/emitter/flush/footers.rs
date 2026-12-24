//! Rebuilding the "detailed explanations" footer to name only the codes still shown.

use std::collections::HashSet;

use cargo_cgp_explain_footer::{is_explain_footer_text, rebuild_footer};
use rustc_errors::{DiagInner, DiagMessage, Level, Style};

use crate::emitter::edit::main_message_text;

/// Rewrite the trailing "detailed explanations" footer of a flushed diagnostic list so it names
/// `rustc --explain` codes only for errors still shown, as [`rebuild_footer`] decides it.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/dropped-suggestions.md`.
pub fn rebuild_explain_footers(to_emit: &mut Vec<DiagInner>) {
    let is_footer = |diag: &DiagInner| {
        diag.level() == Level::FailureNote
            && main_message_text(diag).is_some_and(is_explain_footer_text)
    };
    let shown: HashSet<String> = to_emit
        .iter()
        .filter(|diag| diag.level() != Level::FailureNote)
        .filter_map(|diag| diag.code)
        .map(|code| code.to_string())
        .collect();
    let lines: Vec<&str> = to_emit
        .iter()
        .filter(|diag| is_footer(diag))
        .filter_map(main_message_text)
        .collect();
    let Some(rebuilt) = rebuild_footer(&lines, |code| shown.contains(code)) else {
        return;
    };
    let mut rebuilt = rebuilt.into_iter();
    *to_emit = to_emit
        .drain(..)
        .filter_map(|diag| {
            if !is_footer(&diag) {
                return Some(diag);
            }
            let text = rebuilt.next().flatten()?;
            Some(footer_note(&diag, &text))
        })
        .collect();
}

/// A rebuilt "detailed explanations" footer note: `template` cloned from the original footer
/// diagnostic (keeping its `FailureNote` level and empty span) with `message` as its only text.
fn footer_note(template: &DiagInner, message: &str) -> DiagInner {
    let mut note = template.clone();
    note.messages = vec![(DiagMessage::Str(message.to_string().into()), Style::NoStyle)];
    note
}
