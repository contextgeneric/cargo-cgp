//! Deciding what a `?` on a foreign error needs (`[CGP-E080]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_facts::{
    CanRecognizeMacroImpl, CanRenderTy, GeneratedContext, HasDefIdType, HasSpanType, HasTyType,
};
use cgp::prelude::*;

use crate::{
    BodySite, CanListQuestionMarks, CanListRaisedSources, CanReadReturnedError,
    CanReadWrittenAlias, CanRecognizeErrorTrait, HasBodySiteType, HasErrorBodyTypes,
    HasWrittenAliasType, QuestionMark, QuestionMarkOnForeignError, WrittenAlias,
};

/// The foreign error that the `?` at `caret` cannot convert, or `None` when the error is about
/// something else.
///
/// Postcondition: `Some` exactly when all of these hold for the first `?` at `caret` whose function
/// returns a `Result`:
///
/// - it stands in the impl of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`, and outside a
///   closure and an `async` block.
/// - the error of its function's `Result` is that of [the context](IsContextError).
/// - the error type of its own `Result` can be read.
///
/// A `?` in a closure or a block returns from there, whose type only the compiler's type check
/// gives.
///
/// The error is `declared` when a bound that the impl states raises exactly that type, on whatever
/// type the bound is. A bound over every lifetime does not count.
///
/// One macro of the program can write several `?`s at one place. The error is on a conversion into
/// the error of a `Result`, so a `?` in a constant, or in a function that returns another type, is
/// passed over.
#[cgp_fn]
#[uses(
    CanListQuestionMarks,
    CanRecognizeMacroImpl,
    CanReadReturnedError,
    IsContextError,
    CanListRaisedSources,
    CanRenderTy
)]
#[use_type(
    HasSpanType.Span,
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open QuestionMark},
)]
pub fn classify_question_mark_on_foreign_error(
    &self,
    caret: Span,
) -> Option<QuestionMarkOnForeignError> {
    let marks: Vec<QuestionMark> = self.question_marks_at(caret);
    let (mark, returned) = marks.into_iter().find_map(|mark| {
        let site: BodySite = mark.site;
        Some((mark, self.returned_error(site.function)?))
    })?;
    let site: BodySite = mark.site;
    let impl_did = site.impl_did?;
    let source = mark.error?;
    if site.in_closure
        || !self.is_definition_impl(impl_did)
        || !self.is_context_error(returned, impl_did)
    {
        return None;
    }
    Some(QuestionMarkOnForeignError {
        source: self.render_ty(source),
        declared: self.raised_sources(impl_did).contains(&source),
    })
}

/// Whether `ty` is the abstract error of the context in the impl `impl_did` of a definition,
/// `HasErrorType::Error` of CGP's trait.
///
/// The error of another type parameter, as `Other::Error`, is not, since the magic methods raise
/// the context's alone. In an impl for a type of the program, no error is abstract.
#[cgp_fn]
#[uses(CanReadWrittenAlias, CanRecognizeErrorTrait, GeneratedContext)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasWrittenAliasType.{open WrittenAlias})]
pub fn is_context_error(&self, ty: Ty, impl_did: DefId) -> bool {
    let Some(WrittenAlias::Associated {
        trait_did, self_ty, ..
    }) = self.written_alias(ty)
    else {
        return false;
    };
    self.is_error_type_trait(trait_did)
        && self
            .generated_context(impl_did)
            .is_some_and(|(context, _)| context == self_ty)
}
