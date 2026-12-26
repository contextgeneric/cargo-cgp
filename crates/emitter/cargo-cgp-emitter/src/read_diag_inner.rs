//! The provider of a stage's readers over rustc's own diagnostic.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_rustc_diag::{diag_mentions, diagnostic_spans, main_message_text};
use cargo_cgp_stage::{
    ArgumentReader, ArgumentReaderComponent, DiagnosticReader, DiagnosticReaderComponent,
    HasDiagnosticType, MessageSearcher, MessageSearcherComponent, NoteReader, NoteReaderComponent,
    SpanReader, SpanReaderComponent,
};
use cgp::prelude::*;
use rustc_errors::{DiagArgValue, DiagInner, DiagMessage, Style};
use rustc_span::Span;

/// Reads rustc's own diagnostic.
pub struct ReadDiagInner;

#[cgp_impl(ReadDiagInner)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner}, HasSpanType.{Span = Span})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        diag.code.map(|code| code.as_u32())
    }

    fn main_message(diag: &Diagnostic) -> Option<&str> {
        main_message_text(diag)
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.span.primary_span()
    }
}

#[cgp_impl(ReadDiagInner)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner})]
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        let in_messages = |messages: &[(DiagMessage, Style)]| {
            messages
                .iter()
                .any(|(message, _)| matches!(message, DiagMessage::Str(text) if accepts(text)))
        };
        in_messages(&diag.messages)
            || diag
                .children
                .iter()
                .any(|child| in_messages(&child.messages))
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag_mentions(diag, accepts)
    }
}

#[cgp_impl(ReadDiagInner)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner})]
impl NoteReader {
    fn notes(diag: &Diagnostic) -> Vec<String> {
        let whole = |parts: &[(DiagMessage, Style)]| {
            parts
                .iter()
                .map(|(message, _)| match message {
                    DiagMessage::Str(text) => Some(text.as_ref()),
                    _ => None,
                })
                .collect::<Option<String>>()
        };
        let children = diag.children.iter();
        children
            .filter_map(|child| whole(&child.messages))
            .collect()
    }
}

#[cgp_impl(ReadDiagInner)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner}, HasSpanType.{Span = Span})]
impl SpanReader {
    fn labelled_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.span
            .span_labels()
            .into_iter()
            .map(|label| label.span)
            .collect()
    }

    fn primary_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.span.primary_spans().to_vec()
    }

    fn secondary_span(diag: &Diagnostic) -> Option<Span> {
        diag.span
            .span_labels()
            .into_iter()
            .find(|label| !label.is_primary)
            .map(|label| label.span)
    }

    fn all_spans(diag: &Diagnostic) -> Vec<Span> {
        diagnostic_spans(diag)
    }
}

#[cgp_impl(ReadDiagInner)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner})]
impl ArgumentReader {
    fn argument<'a>(diag: &'a Diagnostic, name: &str) -> Option<&'a str> {
        match diag.args.get(name) {
            Some(DiagArgValue::Str(value)) => Some(value),
            _ => None,
        }
    }
}
