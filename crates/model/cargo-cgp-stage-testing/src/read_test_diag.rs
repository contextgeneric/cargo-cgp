//! The provider that reads a [`TestDiag`] for a stage.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    ArgumentReader, ArgumentReaderComponent, DiagnosticReader, DiagnosticReaderComponent,
    HasDiagnosticType, MessageSearcher, MessageSearcherComponent, NoteReader, NoteReaderComponent,
    SpanReader, SpanReaderComponent,
};
use cgp::prelude::*;

use crate::TestDiag;

/// Reads a [`TestDiag`] over the context's own span type, for every component by which a stage
/// reads a diagnostic.
pub struct ReadTestDiag;

#[cgp_impl(ReadTestDiag)]
#[use_type(HasSpanType.Span, HasDiagnosticType.{Diagnostic = TestDiag<Span>})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        diag.code
    }

    fn main_message(diag: &Diagnostic) -> Option<&str> {
        diag.message
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.caret
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasSpanType.Span, HasDiagnosticType.{Diagnostic = TestDiag<Span>})]
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        let mut messages = diag.message.iter().chain(&diag.notes);
        messages.any(|text| accepts(text))
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        let messages = diag.message.iter().chain(&diag.notes);
        messages.chain(&diag.labels).any(|text| accepts(text))
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasSpanType.Span, HasDiagnosticType.{Diagnostic = TestDiag<Span>})]
impl NoteReader {
    fn notes(diag: &Diagnostic) -> Vec<String> {
        diag.notes.iter().map(|&text| text.to_owned()).collect()
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasSpanType.Span, HasDiagnosticType.{Diagnostic = TestDiag<Span>})]
impl ArgumentReader {
    fn argument<'a>(diag: &'a Diagnostic, name: &str) -> Option<&'a str> {
        let mut found = diag.arguments.iter().filter(|(of, _)| *of == name);
        found.next().map(|(_, text)| *text)
    }
}

/// The caret comes first, as rustc lists it among the labelled spans.
#[cgp_impl(ReadTestDiag)]
#[use_type(HasSpanType.Span, HasDiagnosticType.{Diagnostic = TestDiag<Span>})]
impl SpanReader {
    fn labelled_spans(diag: &Diagnostic) -> Vec<Span> {
        let labels = diag.label_places.iter().copied();
        diag.caret.into_iter().chain(labels).collect()
    }

    fn primary_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().collect()
    }

    fn secondary_span(diag: &Diagnostic) -> Option<Span> {
        diag.label_places.first().copied()
    }

    fn all_spans(diag: &Diagnostic) -> Vec<Span> {
        let places = diag.label_places.iter().chain(&diag.note_places);
        diag.caret.into_iter().chain(places.copied()).collect()
    }
}
