//! Naming the cause that a source error without an error kind is.

use cargo_cgp_facts::{CanRecognizeLocalType, CanRenderTy, HasTraitRefType, HasTyType};
use cgp::prelude::*;

use crate::raiser_route::CanFindRaiserRoute;
use crate::{
    CanCheckFormat, CanFindTypeWithoutError, CanFindTypeWithoutKind, CanReadRaiser, ErrorKindFix,
    FormatTrait, HasRaiserType, Raiser, SourceWithoutErrorKind,
};

/// The cause that `bound` is, where it asks a type for its error kind. `parent` is the obligation
/// above it, and `context` the one that the failure is about.
///
/// Postcondition: `None` where `bound` asks for another trait. Otherwise, `parent` decides:
///
/// - **An error raiser:** the cause names the whole type, for the context that the raiser serves.
///   The fix has the [`ErrorRoute`](crate::ErrorRoute) that this context's wiring gives the raiser.
/// - **Anything else:** the cause names the type that [`CanFindTypeWithoutError`] finds, such as
///   `E` for a `Box<E>`, and it is `None` where that finds no type. It is for `context`, and its
///   fix has no route.
///
/// The fix also says which trait formats the type, `Display` before `Debug`, and whether the
/// program can implement `Error` for it. The program can where it defines the type and has no impl
/// for it yet.
///
/// Precondition: `bound` does not hold, and those of [`CanCheckFormat`] and [`CanRenderTy`].
#[cgp_fn(CanNameSourceCause)]
#[uses(
    CanFindTypeWithoutKind,
    CanReadRaiser,
    CanFindTypeWithoutError,
    CanRecognizeLocalType,
    CanCheckFormat,
    CanFindRaiserRoute,
    CanRenderTy
)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef, HasRaiserType.{open Raiser})]
pub fn source_cause(
    &self,
    bound: TraitRef,
    parent: Option<TraitRef>,
    context: Ty,
) -> Option<SourceWithoutErrorKind> {
    let asked = self.type_without_kind(bound)?;
    let raiser: Option<Raiser> = parent.and_then(|parent| self.raiser_of(parent));
    let lacking = self.type_without_error(asked);
    // Another raiser can take the type as it is, so a raiser's source is named whole.
    let source = match raiser {
        Some(_) => asked,
        None => lacking?,
    };
    let formats = [FormatTrait::Display, FormatTrait::Debug];
    Some(SourceWithoutErrorKind {
        source: self.render_ty(source),
        context: self.render_ty(raiser.map_or(context, |raiser| raiser.context)),
        fix: ErrorKindFix {
            local: lacking == Some(source) && self.is_local_type(source),
            format: formats
                .into_iter()
                .find(|&format| self.is_formatted_by(source, format)),
            route: raiser.and_then(|raiser| self.raiser_route(raiser.context, raiser.provider)),
        },
    })
}
