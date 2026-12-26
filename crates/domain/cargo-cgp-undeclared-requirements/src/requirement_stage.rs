//! The stage for a requirement of a component that a provider does not declare.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{CanReadByteRange, HasDefIdType, HasSpanType};
use cargo_cgp_item_names::CGP_IMPL_CONTEXT_PARAM;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_signals::unresolved_type_in_text;
use cargo_cgp_stage::{
    CanEditBuffer, CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx,
    HasReshapeType, ReshapeOf, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{
    AbstractTypeUse, ClassifyUndeclaredRequirement, HasUnimportedMemory, Requirement,
    UndeclaredRequirement, UnimportedAbstractType, UnmetRequirement, names_requirement_text,
};

/// Rewords the first `E0277` on the generated `__Context__` that a provider gets for a requirement
/// of its component that it does not declare, naming the provider trait, the provider, and each
/// declaration, and drops the later ones that a declaration makes hold too
/// ([`names_requirement_text`]). An error on another bound of the context is left. An abstract type
/// among them that the provider uses without importing is reported as that use instead
/// ([`IsExplainedByUse`]). The caret moves to the macro's call site, without rustc's note that the
/// error originates in the macro.
#[cgp_impl(new UndeclaredRequirementStage)]
#[uses(
    HasUnimportedMemory,
    CanReadDiagnostic,
    CanSearchMessages,
    IsExplainedByUse,
    CanPlanClass<UndeclaredRequirement>,
)]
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
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag)
                .is_some_and(|text| text.contains(&format!("`{CGP_IMPL_CONTEXT_PARAM}: ")))
        {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        // The facts are asked before the buffer is read, so no query runs under the output's lock.
        let detected = self
            .fact_cx(handle?)
            .classify_undeclared_requirement(caret)?;
        if !Self::has_message(diag, &|text| {
            names_requirement_text(text, &detected.requirements)
        }) {
            return None;
        }
        let reported_impls = &mut self.unimported_memory().requirement_impls;
        if reported_impls.contains(&detected.impl_did) {
            return Some(Claim::Drop);
        }
        reported_impls.push(detected.impl_did);
        let mut requirements = Vec::new();
        for required in detected.requirements {
            if self.is_explained_by_use(&required, detected.impl_did, detected.impl_range) {
                continue;
            }
            let UnmetRequirement {
                bound, type_name, ..
            } = required;
            requirements.push(Requirement {
                import: type_name.map(|name| format!("{bound}.{name}")),
                bound,
            });
        }
        if requirements.is_empty() {
            return Some(Claim::Drop);
        }
        let undeclared = UndeclaredRequirement {
            provider_trait: detected.provider_trait,
            provider: detected.provider,
            requirements,
        };
        Some(Claim::Take(self.reshape_of(&undeclared)))
    }
}

/// Whether `required` is an abstract type that the impl `impl_did`, at `impl_range`, uses without
/// importing it, so that the report of the use covers the requirement too: a report that was made
/// or collected, or the one that [`ConvertUnresolvedType`] makes.
#[cgp_fn]
#[uses(HasUnimportedMemory, ConvertUnresolvedType)]
#[use_type(HasDefIdType.DefId)]
pub fn is_explained_by_use(
    &mut self,
    required: &UnmetRequirement<DefId>,
    impl_did: DefId,
    impl_range: ByteRange,
) -> bool {
    let Some(type_name) = &required.type_name else {
        return false;
    };
    let used = AbstractTypeUse {
        trait_did: required.trait_did,
        item: impl_did,
    };
    let memory = self.unimported_memory();
    if memory.reported.contains(&used) || memory.collected.contains(&used) {
        return true;
    }
    let unimported = UnimportedAbstractType {
        type_name: type_name.clone(),
        trait_name: required.bound.clone(),
    };
    let is_converted = self.convert_unresolved_type(&unimported, impl_range);
    if is_converted {
        self.unimported_memory().reported.push(used);
    }
    is_converted
}

/// Turn the buffered `E0425` "cannot find type" of `unimported` inside the impl at `impl_range`
/// into the `[CGP-E035]` report of the type, and drop the later ones for the same name in the impl.
/// Name resolution reports a bare `Error` before the compiler can say which trait declares it, so
/// the requirement that names the trait is where the use is recognized. Returns whether one was
/// found.
#[cgp_fn]
#[uses(
    CanReadDiagnostic,
    CanReadByteRange,
    CanEditBuffer,
    CanPlanClass<UnimportedAbstractType>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
pub fn convert_unresolved_type(
    &mut self,
    unimported: &UnimportedAbstractType,
    impl_range: ByteRange,
) -> bool {
    let is_use = |diag: &Diagnostic| {
        Self::code(diag) == Some(425)
            && Self::main_message(diag).and_then(unresolved_type_in_text)
                == Some(unimported.type_name.as_str())
            && Self::primary_span(diag)
                .is_some_and(|span| impl_range.contains(Self::byte_range(span)))
    };
    let reshape: Reshape = self.reshape_of(unimported);
    self.reshape_first(&is_use, reshape).is_some()
}
