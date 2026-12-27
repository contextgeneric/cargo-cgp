//! Dropping a suggestion that names an identifier a CGP macro generated, or eliding the lifetime
//! such a suggestion would insert.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/emitter/dropped-suggestions.md`.

use cargo_cgp_buffer::BufEntry;
use cargo_cgp_macro_names::{ELIDED_LIFETIME_HELP, elide_generated_lifetimes, reserved_names};
use cargo_cgp_rustc_diag::{drop_attribute_splices, retain_substitutions};
use cargo_cgp_rustc_handle::links_cgp;
use rustc_errors::codes::E0106;
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, DiagMessage, Substitution, SubstitutionPart,
    Suggestions,
};
use rustc_middle::ty::TyCtxt;
use rustc_span::source_map::SourceMap;

use crate::with_registered_buffer;

/// Edit every diagnostic that is buffered as it stands as the emitter does for a later one: drop
/// each suggestion that splices an attribute ([`drop_attribute_splices`]), write an `E0106`
/// suggestion's generated lifetime as `'_`, and drop each suggested substitution that inserts a
/// reserved name the source file it edits never writes ([`drop_generated_names`]). A pending
/// diagnostic and a resolved failure are left alone, as is a crate that does not link CGP. Call
/// once name resolution is over, while a `TyCtxt` is available.
pub fn drop_buffered_macro_suggestions(tcx: TyCtxt<'_>) {
    if !links_cgp(tcx) {
        return;
    }
    let source_map = tcx.sess.source_map();
    with_registered_buffer(|buffer| {
        for entry in buffer {
            if let BufEntry::Plain(diag) = entry {
                drop_attribute_splices(diag);
                drop_generated_names(diag, source_map);
            }
        }
    });
}

/// Write an `E0106`'s generated lifetimes as `'_`, then drop each substitution of `diag`'s
/// suggestions that inserts a reserved name the file it edits does not contain, and a suggestion
/// left with none. Call it only for a crate that uses CGP.
pub fn drop_generated_names(diag: &mut DiagInner, source_map: &SourceMap) {
    if diag.code == Some(E0106) {
        elide_generated_lifetime_suggestions(diag, source_map);
    }
    retain_substitutions(diag, |substitution| {
        !inserts_generated_name(source_map, substitution)
    });
}

/// Write each generated lifetime that `diag`'s suggestions insert as the elided `'_`. rustc fills a
/// walk's missing lifetime with the walk's `'__a__`. The user's own signature elides that lifetime,
/// so `'_` names it. The tool does not check the fix, so it is `MaybeIncorrect`.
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
                // Elide every part: a short-circuiting `any` would stop at the first.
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
