//! The edits that repair a wiring name, as a fix an editor or `cargo fix` applies.
//!
//! A fix makes its edits and keeps the name the error points at unchanged, as a part of its own.
//! An editor offers a check's fix only on the fix's own spans, and the edits are often elsewhere,
//! so the unchanged part puts the fix where the reader looks. The import of a component not in
//! scope ([`import_fix`](ImportFix::import_fix)) inserts its `use` line where rustc places its own
//! import suggestion. The component named in a provider header's attribute is built beside the
//! header, with the same `use` line when the key is not in scope there. The fix of a misspelled
//! key ([`similar_component_fix`](SimilarComponentFix::similar_component_fix)) needs no such part,
//! since it replaces the name itself.

use cargo_cgp_facts::{CanReadByteRange, CanReadSourceText, HasDefIdType, HasSpanType};
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    COMPONENT_IMPORT_FIX_MESSAGE, CanCountImportPaths, CanFindUsePlace, CanRecognizeEditablePlace,
    ComponentNotImported, HasUsePlaceType, SIMILAR_COMPONENT_MESSAGE, UsePlace,
    component_import_line,
};

/// The fix worded `message` that makes `edits` and keeps the name at `name_span` unchanged, as a
/// part of its own. `None` when a place is not one the program can edit, or the places are in
/// different files.
///
/// Postcondition: the parts are in the order of the source.
#[cgp_fn]
#[uses(CanRecognizeEditablePlace, CanReadSourceText, CanReadByteRange)]
#[use_type(HasSpanType.Span, HasReshapeType.{open Suggestion})]
pub fn name_fix(
    &self,
    message: &str,
    edits: Vec<(Span, String)>,
    name_span: Span,
    machine_applicable: bool,
) -> Option<Suggestion> {
    if !self.can_offer_fix(name_span)
        || !edits
            .iter()
            .all(|(span, _)| self.can_edit_with(*span, name_span))
    {
        return None;
    }
    let mut parts = edits;
    parts.push((name_span, self.source_text(name_span)?));
    parts.sort_by_key(|(span, _)| Self::byte_range(*span).lo);
    Some(Suggestion {
        message: message.to_owned(),
        parts,
        machine_applicable,
    })
}

/// The edit that inserts `use {path};` into the module that holds `owner`, as a line of its own.
/// `None` when the module has no place for a `use` line that the program wrote.
#[cgp_fn]
#[uses(CanFindUsePlace)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span, HasUsePlaceType.{open UsePlace})]
pub fn import_edit(&self, owner: DefId, path: &str) -> Option<(Span, String)> {
    let place: UsePlace = self.use_place(owner)?;
    let line = component_import_line(path, place.before_use, &place.indent);
    Some((place.span, line))
}

/// The fix that imports the key `marker` into the module that holds `owner`, for `name`, a
/// component not in scope, at `name_span`. It is machine-applicable when one path alone imports the
/// key there. `None` when the module has no place for a `use` line that the program wrote, such as
/// one that a macro generated whole.
#[cgp_fn]
#[uses(ImportEdit, NameFix, CanCountImportPaths)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span, HasReshapeType.{open Suggestion})]
pub fn import_fix(
    &self,
    owner: DefId,
    marker: DefId,
    name: &ComponentNotImported,
    name_span: Span,
) -> Option<Suggestion> {
    let edit = self.import_edit(owner, &name.path)?;
    let one_path = self.has_one_import_path(marker, owner);
    self.name_fix(
        COMPONENT_IMPORT_FIX_MESSAGE,
        vec![edit],
        name_span,
        one_path,
    )
}

/// The fix that writes the similar name `component` in place of the key at `span`, for the reader
/// to choose. `None` when the program cannot edit the place, as in a macro's body.
#[cgp_fn]
#[uses(CanRecognizeEditablePlace)]
#[use_type(HasSpanType.Span, HasReshapeType.{open Suggestion})]
pub fn similar_component_fix(&self, component: &str, span: Span) -> Option<Suggestion> {
    self.can_offer_fix(span).then(|| Suggestion {
        message: SIMILAR_COMPONENT_MESSAGE.to_owned(),
        parts: vec![(span, component.to_owned())],
        machine_applicable: false,
    })
}
