//! Dropping a suggestion that names an identifier a CGP macro generated, or eliding the lifetime
//! such a suggestion would insert.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/diagnostic-reshapes.md`.

use cargo_cgp_error_processing::{ELIDED_LIFETIME_HELP, elide_generated_lifetimes, reserved_names};
use rustc_errors::codes::E0106;
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, DiagMessage, Substitution, SubstitutionPart,
    Suggestions,
};
use rustc_middle::ty::TyCtxt;
use rustc_span::source_map::SourceMap;

use crate::emitter::buffer::BufEntry;
use crate::emitter::edit::retain_substitutions;
use crate::emitter::output::with_registered_buffer;
use crate::resolve;

/// Edit every buffered diagnostic as [`drop_generated_names`] does: write an `E0106` suggestion's
/// generated lifetime as `'_`, then drop each suggested substitution that inserts a reserved name
/// the source file it edits never writes. Call once name resolution is over, while a `TyCtxt` is
/// available.
pub fn drop_generated_name_suggestions(tcx: TyCtxt<'_>) {
    if !resolve::query::links_cgp(tcx) {
        return;
    }
    let source_map = tcx.sess.source_map();
    with_registered_buffer(|buffer| {
        for entry in buffer {
            if let BufEntry::Plain(diag) = entry {
                drop_generated_names(diag, source_map);
            }
        }
    });
}

/// Drop each substitution of `diag`'s suggestions that inserts a reserved name the file it edits
/// does not contain, and a suggestion left with none, after an `E0106`'s generated lifetimes are
/// written as `'_`. Call it only for a crate that uses CGP.
pub fn drop_generated_names(diag: &mut DiagInner, source_map: &SourceMap) {
    if diag.code == Some(E0106) {
        elide_generated_lifetime_suggestions(diag, source_map);
    }
    retain_substitutions(diag, |substitution| {
        !inserts_generated_name(source_map, substitution)
    });
}

/// Write each generated lifetime that `diag`'s suggestions insert as the elided `'_`. A missing
/// lifetime that rustc fills with a walk's `'__a__` is one the user's own signature elides, so `'_`
/// names the lifetime the signature's elision gives; the fix is `MaybeIncorrect`, since the tool
/// does not check it.
///
/// Postcondition: a suggestion each of whose substitutions held a generated lifetime is worded
/// [`ELIDED_LIFETIME_HELP`]; one that also holds other alternatives keeps rustc's wording, which
/// names no single lifetime; substitutions that the elision makes equal are kept once.
fn elide_generated_lifetime_suggestions(diag: &mut DiagInner, source_map: &SourceMap) {
    let elide_part = |part: &mut SubstitutionPart| {
        let written = source_map.lookup_source_file(part.span.lo()).src.clone();
        let is_generated = |name: &str| {
            !written
                .as_deref()
                .is_some_and(|source| source.contains(name))
        };
        elide_generated_lifetimes(&part.snippet, is_generated)
            .map(|snippet| part.snippet = snippet)
            .is_some()
    };
    let edit = |suggestion: &mut CodeSuggestion| {
        let elided: Vec<bool> = suggestion
            .substitutions
            .iter_mut()
            .map(|substitution| {
                // Every part is elided, so no short-circuiting `any`.
                let mut elided = false;
                for part in &mut substitution.parts {
                    elided |= elide_part(part);
                }
                elided
            })
            .collect();
        if !elided.contains(&true) {
            return;
        }
        let mut kept: Vec<Substitution> = Vec::new();
        for substitution in std::mem::take(&mut suggestion.substitutions) {
            if !kept.contains(&substitution) {
                kept.push(substitution);
            }
        }
        suggestion.substitutions = kept;
        if !elided.contains(&false) {
            suggestion.msg = DiagMessage::Str(ELIDED_LIFETIME_HELP.into());
        }
        suggestion.applicability = Applicability::MaybeIncorrect;
    };
    match &mut diag.suggestions {
        Suggestions::Enabled(suggestions) => suggestions.iter_mut().for_each(edit),
        Suggestions::Sealed(suggestions) => suggestions.iter_mut().for_each(edit),
        Suggestions::Disabled => {}
    }
}

/// Whether `substitution` writes a reserved name that the file it edits does not contain, so the
/// name can only come from a macro's expansion.
fn inserts_generated_name(source_map: &SourceMap, substitution: &Substitution) -> bool {
    substitution.parts.iter().any(|part| {
        let written = source_map.lookup_source_file(part.span.lo()).src.clone();
        reserved_names(&part.snippet).into_iter().any(|name| {
            !written
                .as_deref()
                .is_some_and(|source| source.contains(name))
        })
    })
}
