//! The rustc-free text transforms, applied to a diagnostic's messages and labels in place.

use std::borrow::Cow;

use cargo_cgp_postprocess::{HasMessageCx, PostprocessFragments, PostprocessText};
use cargo_cgp_text_pass::Origin;
use cgp::prelude::*;
use rustc_errors::{DiagInner, DiagMessage, MultiSpan, Style};
use rustc_span::Span;

use crate::readers::mentions_hasfield_impls;
use crate::spans::rebuilt_multispan;

/// Rewrite each plain-string message in place through `rewrite`, leaving its style and any
/// Fluent message untouched. Returns whether any message changed.
pub fn rewrite_messages<S>(
    messages: &mut [(DiagMessage, S)],
    rewrite: impl Fn(&str) -> Option<String>,
) -> bool {
    let mut changed = false;
    for (message, _) in messages.iter_mut() {
        if let DiagMessage::Str(text) = message
            && let Some(rewritten) = rewrite(text)
        {
            *message = DiagMessage::Str(Cow::Owned(rewritten));
            changed = true;
        }
    }
    changed
}

/// Post-process a message in place through [`PostprocessText`], leaving any Fluent message
/// untouched. Each styled fragment is processed first, then the fragments are read together
/// ([`PostprocessFragments`]), and the message collapses to one unstyled string only when that
/// recovers a construct.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/post-processing.md`.
#[cgp_fn]
#[uses(PostprocessText, PostprocessFragments)]
pub fn postprocess_messages(&self, messages: &mut Vec<(DiagMessage, Style)>) {
    for (message, _) in messages.iter_mut() {
        if let DiagMessage::Str(text) = message
            && let Some(rewritten) = self.postprocess_text(text)
        {
            *message = DiagMessage::Str(Cow::Owned(rewritten));
        }
    }

    // Only a wholly plain-string message can be read as one line; a Fluent fragment has no text
    // here to join, so such a message keeps its per-fragment result.
    let fragments: Vec<&str> = messages
        .iter()
        .filter_map(|(message, _)| match message {
            DiagMessage::Str(text) => Some(text.as_ref()),
            _ => None,
        })
        .collect();
    if fragments.len() != messages.len() {
        return;
    }

    if let Some(joined) = self.postprocess_fragments(&fragments) {
        *messages = vec![(DiagMessage::Str(Cow::Owned(joined)), Style::NoStyle)];
    }
}

/// Post-process each of a [`MultiSpan`]'s labels: the caret and secondary-label text the
/// emitter renders alongside the source. The span is rebuilt only when a label actually
/// changes, so an unaffected diagnostic keeps its exact `MultiSpan`.
#[cgp_fn]
#[uses(PostprocessText)]
pub fn postprocess_multispan(&self, span: &mut MultiSpan) {
    let labels: Vec<(Span, DiagMessage)> = span.span_labels_raw().to_vec();
    if labels.is_empty() {
        return;
    }

    let mut changed = false;
    let new_labels: Vec<(Span, DiagMessage)> = labels
        .into_iter()
        .map(|(span, message)| {
            if let DiagMessage::Str(text) = &message
                && let Some(rewritten) = self.postprocess_text(text)
            {
                changed = true;
                (span, DiagMessage::Str(Cow::Owned(rewritten)))
            } else {
                (span, message)
            }
        })
        .collect();
    if !changed {
        return;
    }
    *span = rebuilt_multispan(span, new_labels);
}

/// Post-process every message and span label of `diag` and its children, over the context that
/// [`HasMessageCx`] builds: the final cleanup pass after a transform. Whether the program's context
/// implements `HasField` for any field is a fact of the whole diagnostic (the "similar impl"
/// landmark can sit far from the clause), so it is decided once up front, and every message reads
/// it from the context. `origin` says whether the tool rewrote the diagnostic (see [`Origin`]).
#[cgp_fn]
pub fn postprocess_diag(&self, diag: &mut DiagInner, origin: Origin)
where
    Self: for<'a> HasMessageCx<'a, MessageCx: PostprocessMessages + PostprocessMultispan>,
{
    let cx = self.message_cx(origin, mentions_hasfield_impls(diag));
    cx.postprocess_messages(&mut diag.messages);
    cx.postprocess_multispan(&mut diag.span);
    for child in &mut diag.children {
        cx.postprocess_messages(&mut child.messages);
        cx.postprocess_multispan(&mut child.span);
    }
}
