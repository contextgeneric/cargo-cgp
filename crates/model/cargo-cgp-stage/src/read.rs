//! What a stage reads of a diagnostic, as components.

use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

use crate::HasDiagnosticType;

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
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool;

    /// Whether `accepts` holds for a plain-string message or span label of the diagnostic or of a
    /// child.
    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool;
}

/// Reading the notes and helps of a diagnostic whole.
#[cgp_component(NoteReader)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub trait CanReadNotes {
    /// The text of each child of the diagnostic, in order. A child can hold its text in parts, so
    /// that a part of a type stands out, and its parts are joined here. One with a part that is no
    /// plain string is left out.
    fn notes(diag: &Diagnostic) -> Vec<String>;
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
