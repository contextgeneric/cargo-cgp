//! The stage for a type that is not well-formed since a requirement is not declared.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx, HasReshapeType, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::{
    AbstractTypeUse, ClassifyUndeclaredRequirement, HasUnimportedMemory,
    is_ill_formed_by_requirements, names_ill_formed_context_type_text,
};

/// Drops an error on a type of a provider that is not well-formed only because the provider does
/// not declare a requirement of its component, as `<__Context__ as HasErrorType>::Error` is without
/// the import. rustc reports each such type, without a code, and each method that has one as
/// stricter than its trait, with an `E0276`.
///
/// The error is dropped only when another one stands for its cause: a report on the provider's
/// requirements, made or [collected](crate::UnimportedMemory::collected_impls), or on the use of
/// the type itself.
#[cgp_impl(new IllFormedTypeStage)]
#[uses(HasUnimportedMemory, CanReadDiagnostic, CanSearchMessages)]
#[use_type(
    HasDiagnosticType.Diagnostic,
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasReshapeType.Reshape,
)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyUndeclaredRequirement
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if !matches!(Self::code(diag), None | Some(276))
            || !Self::has_text(diag, &names_ill_formed_context_type_text)
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let detected = self
            .fact_cx(handle?)
            .classify_undeclared_requirement(caret)?;
        let impl_did = detected.impl_did;
        let memory = self.unimported_memory();
        let mut explained = detected.requirements;
        if !memory.requirement_impls.contains(&impl_did)
            && !memory.collected_impls.contains(&impl_did)
        {
            explained.retain(|required| {
                let used = AbstractTypeUse {
                    trait_did: required.trait_did,
                    item: impl_did,
                };
                memory.reported.contains(&used) || memory.collected.contains(&used)
            });
        }
        Self::has_text(diag, &|text| {
            is_ill_formed_by_requirements(text, &explained)
        })
        .then_some(Claim::Drop)
    }
}
