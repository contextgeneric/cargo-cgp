//! Replacing the compiler's help on a `#[use_type]` import that misspells its associated type, from
//! the driver's `after_expansion` callback. The detection runs with the output's lock released, as
//! in the name-resolution pass.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_undeclared_requirements::{unresolved_assoc_type, use_type_misspelling_help};
use cgp::prelude::*;
use rustc_errors::codes::E0576;
use rustc_errors::{CodeSuggestion, Sublevel};
use rustc_span::Span;

use crate::detect::ClassifyUseTypeMisspelling;
use crate::emitter::buffer::BufEntry;
use crate::emitter::buffer_pass::buffer_pass;
use crate::emitter::edit::{main_message_text, retain_suggestions, subdiag};
use crate::resolve::query::{HasTcx, links_cgp};

/// Replace the compiler's help on each buffered `E0576` that a misspelled `#[use_type]` import
/// produced. Call once name resolution is over. A panic in the detection leaves every diagnostic as
/// rustc wrote it.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ClassifyUseTypeMisspelling)]
#[use_type(HasSpanType.{Span = Span})]
pub fn reshape_use_type_misspellings<'tcx>(&self) {
    if !links_cgp(self.tcx()) {
        return;
    }
    buffer_pass(
        missing_associated_types,
        |candidates| {
            candidates
                .iter()
                .map(|(_, span, type_name, trait_name, notes)| {
                    self.classify_use_type_misspelling(*span, type_name, trait_name, notes)
                })
                .collect::<Vec<_>>()
        },
        |buffer, candidates, misspellings| {
            for ((index, span, ..), misspelling) in candidates.iter().zip(misspellings) {
                let Some(misspelling) = misspelling else {
                    continue;
                };
                let Some(BufEntry::Plain(diag)) = buffer.get_mut(*index) else {
                    continue;
                };
                retain_suggestions(diag, |suggestion| !edits_span(suggestion, *span));
                diag.children.push(subdiag(
                    Sublevel::Help,
                    use_type_misspelling_help(&misspelling),
                ));
            }
        },
    );
}

/// Whether a substitution of `suggestion` edits the text at `span`.
fn edits_span(suggestion: &CodeSuggestion, span: Span) -> bool {
    suggestion
        .substitutions
        .iter()
        .flat_map(|substitution| &substitution.parts)
        .any(|part| part.span.overlaps(span))
}

/// Each buffered `E0576` "cannot find associated type `name` in trait `Trait`", as its buffer
/// index, primary span, type name, trait name, and the spans its notes point at, in buffer order.
fn missing_associated_types(buffer: &[BufEntry]) -> Vec<(usize, Span, String, String, Vec<Span>)> {
    buffer
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let BufEntry::Plain(diag) = entry else {
                return None;
            };
            if diag.code != Some(E0576) {
                return None;
            }
            let (type_name, trait_name) = unresolved_assoc_type(main_message_text(diag)?)?;
            let notes = diag
                .children
                .iter()
                .flat_map(|child| child.span.primary_spans().iter().copied())
                .collect();
            Some((
                index,
                diag.span.primary_span()?,
                type_name.to_owned(),
                trait_name.to_owned(),
                notes,
            ))
        })
        .collect()
}
