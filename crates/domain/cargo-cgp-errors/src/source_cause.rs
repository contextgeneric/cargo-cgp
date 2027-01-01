//! Naming the cause that a source error without an error kind is.

use cargo_cgp_facts::{CanRecognizeLocalType, CanRenderTy, HasTraitRefType};
use cgp::prelude::*;

use crate::raiser_route::CanFindRaiserRoute;
use crate::{
    CanCheckFormat, CanFindTypeWithoutKind, CanReadRaiser, ErrorKindFix, FormatTrait,
    HasRaiserType, Raiser, SourceWithoutErrorKind,
};

/// The cause that `bound` is, where it asks a source error for its kind, and the obligation
/// `parent` above it is that of the raiser which takes the source.
///
/// Postcondition: `None` where `bound` is another one, or below another obligation. The fix says
/// whether the program defines the source, which trait formats it, `Display` before `Debug`, and
/// how the context's own wiring routes the raiser, as [`ErrorRoute`](crate::ErrorRoute) has it.
///
/// Precondition: `bound` does not hold, and those of [`CanCheckFormat`] and [`CanRenderTy`].
#[cgp_fn(CanNameSourceCause)]
#[uses(
    CanFindTypeWithoutKind,
    CanReadRaiser,
    CanRecognizeLocalType,
    CanCheckFormat,
    CanFindRaiserRoute,
    CanRenderTy
)]
#[use_type(HasTraitRefType.TraitRef, HasRaiserType.{open Raiser})]
pub fn source_cause(
    &self,
    bound: TraitRef,
    parent: Option<TraitRef>,
) -> Option<SourceWithoutErrorKind> {
    let source = self.type_without_kind(bound)?;
    let Raiser { provider, context } = self.raiser_of(parent?)?;
    let formats = [FormatTrait::Display, FormatTrait::Debug];
    Some(SourceWithoutErrorKind {
        source: self.render_ty(source),
        context: self.render_ty(context),
        fix: ErrorKindFix {
            local: self.is_local_type(source),
            format: formats
                .into_iter()
                .find(|&format| self.is_formatted_by(source, format)),
            route: self.raiser_route(context, provider),
        },
    })
}
