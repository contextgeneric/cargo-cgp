//! What a stage reads of a diagnostic, as components, and their provider over rustc's own.

use cgp::prelude::*;
use rustc_errors::{DiagArgValue, DiagInner, DiagMessage, Style};
use rustc_span::Span;

use crate::emitter::edit::{diag_mentions, diagnostic_spans, main_message_text};
use crate::emitter::pipeline::{HasDiagnosticType, HasSpanType};

/// What nearly every stage's gate reads of a diagnostic.
#[cgp_component(DiagnosticReader)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span)]
pub trait CanReadDiagnostic {
    /// The number of its error code, such as 119 for `E0119`.
    fn code(diag: &Diagnostic) -> Option<u32>;

    /// Its main message, when it is a plain string.
    fn main_message(diag: &Diagnostic) -> Option<&str>;

    /// Its caret.
    fn primary_span(diag: &Diagnostic) -> Option<Span>;
}

/// Searching a diagnostic's texts beyond its main message.
#[cgp_component(MessageSearcher)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub trait CanSearchMessages {
    /// Whether `accepts` holds for a plain-string message of the diagnostic or of a child.
    fn has_message(diag: &Diagnostic, accepts: fn(&str) -> bool) -> bool;

    /// Whether `accepts` holds for a plain-string message or span label of the diagnostic or of a
    /// child.
    fn has_text(diag: &Diagnostic, accepts: fn(&str) -> bool) -> bool;
}

/// Reading a diagnostic's spans beyond its caret.
#[cgp_component(SpanReader)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span)]
pub trait CanReadSpans {
    /// The primary and the labelled spans of the diagnostic itself, without its children's: rustc
    /// lists a primary span that has no label too.
    fn labelled_spans(diag: &Diagnostic) -> Vec<Span>;

    /// The primary spans of the diagnostic itself.
    fn primary_spans(diag: &Diagnostic) -> Vec<Span>;

    /// The first labelled span that is not primary, such as an earlier definition.
    fn secondary_span(diag: &Diagnostic) -> Option<Span>;

    /// Every span that the diagnostic and its children carry.
    fn all_spans(diag: &Diagnostic) -> Vec<Span>;
}

/// Reading a named argument of a message that rustc words through its own message type.
#[cgp_component(ArgumentReader)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub trait CanReadArgument {
    /// The argument's text, when the diagnostic has one of that name and it is a string.
    fn argument<'a>(diag: &'a Diagnostic, name: &str) -> Option<&'a str>;
}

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
    fn has_message(diag: &Diagnostic, accepts: fn(&str) -> bool) -> bool {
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

    fn has_text(diag: &Diagnostic, accepts: fn(&str) -> bool) -> bool {
        diag_mentions(diag, accepts)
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
