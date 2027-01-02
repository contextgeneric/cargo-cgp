//! The stage for a requirement of a component that a provider does not declare.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanEditBuffer, CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx,
    HasReshapeType, ReshapeClass, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{
    AbstractTypeUse, ClassifyUndeclaredRequirement, Declaration, DetectedUndeclaredRequirement,
    HasUnimportedMemory, IsUnresolvedTypeAt, Requirement, UndeclaredRequirement,
    UnimportedAbstractType, UnmetRequirement, names_context_bound_text, names_requirement_text,
    share_a_name,
};

/// Rewords the first `E0277` on the generated `__Context__` that a provider gets for a requirement
/// of its component that it does not declare, naming the provider trait, the provider, and each
/// declaration, and drops the later ones that a declaration makes hold too
/// ([`names_requirement_text`]). An error on another bound of the context is left. An abstract type
/// among them that the provider uses without importing is reported as that use instead
/// ([`IsExplainedByUse`]). The caret moves to the macro's call site, without rustc's note that the
/// error originates in the macro.
///
/// The stage collects the provider's impl before any diagnostic is transformed, so
/// [`IllFormedTypeStage`](crate::IllFormedTypeStage) drops an error on a type that follows from the
/// requirement also when that error comes first.
#[cgp_impl(new UndeclaredRequirementStage)]
#[uses(
    HasUnimportedMemory,
    DetectUndeclared<Handle>,
    IsExplainedByUse,
    CanHelpClass<UndeclaredRequirement>,
    CanPlanClass<UndeclaredRequirement>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn collect_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) {
        if let Some(detected) = self.detect_undeclared(handle, diag) {
            self.unimported_memory()
                .collected_impls
                .push(detected.impl_did);
        }
    }

    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        let detected = self.detect_undeclared(handle, diag)?;
        let reported_impls = &mut self.unimported_memory().requirement_impls;
        if reported_impls.contains(&detected.impl_did) {
            return Some(Claim::Drop);
        }
        reported_impls.push(detected.impl_did);
        let mut unmet = detected.requirements;
        unmet.retain(|required| !self.is_explained_by_use(required, detected.impl_did));
        if unmet.is_empty() {
            return Some(Claim::Drop);
        }
        let requirements = named_requirements(unmet);
        let undeclared = UndeclaredRequirement {
            provider_trait: detected.provider_trait,
            provider: detected.provider,
            requirements,
        };
        Some(Claim::Take(self.reshape_class(&undeclared)))
    }
}

/// Each of `unmet` with its declaration, which none of them has where one name stands for two items
/// among them.
fn named_requirements<DefId: PartialEq>(unmet: Vec<UnmetRequirement<DefId>>) -> Vec<Requirement> {
    let is_ambiguous = share_a_name(&unmet);
    let named = unmet.into_iter().map(|required| {
        let bound = required.bound;
        let declaration = if is_ambiguous || !required.is_declarable {
            Declaration::Unwritable
        } else if let Some(name) = required.type_name {
            Declaration::UseType(format!("{bound}.{name}"))
        } else {
            Declaration::Uses(bound.clone())
        };
        Requirement { bound, declaration }
    });
    named.collect()
}

/// The provider and the requirements that `diag` is about: an `E0277` on the generated context, on
/// a bound that the declaration of one of them makes hold.
#[cgp_fn]
#[uses(CanReadDiagnostic, CanSearchMessages)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasDefIdType.DefId)]
pub fn detect_undeclared<Handle>(
    &self,
    handle: Option<Handle>,
    diag: &Diagnostic,
) -> Option<DetectedUndeclaredRequirement<DefId>>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyUndeclaredRequirement
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    if Self::code(diag) != Some(277)
        || !Self::main_message(diag).is_some_and(names_context_bound_text)
    {
        return None;
    }
    let caret = Self::primary_span(diag)?;
    // The facts are asked before the buffer is read, so no query runs under the output's lock.
    let detected = self
        .fact_cx(handle?)
        .classify_undeclared_requirement(caret)?;
    Self::has_message(diag, &|text| {
        names_requirement_text(text, &detected.requirements)
    })
    .then_some(detected)
}

/// Whether `required` is an abstract type that the impl `impl_did` uses without importing it, so
/// that the report of the use covers the requirement too: a report that was made or collected, or
/// the one that [`ConvertUnresolvedType`] makes.
#[cgp_fn]
#[uses(HasUnimportedMemory, ConvertUnresolvedType)]
#[use_type(HasDefIdType.DefId)]
pub fn is_explained_by_use(&mut self, required: &UnmetRequirement<DefId>, impl_did: DefId) -> bool {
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
    let is_converted = self.convert_unresolved_type(&unimported, &required.bare_uses);
    if is_converted {
        self.unimported_memory().reported.push(used);
    }
    is_converted
}

/// Turn the first buffered `E0425` "cannot find type" at one of `bare_uses`, the bare uses of
/// `unimported` in a provider, into the `[CGP-E035]` report of the type, and drop the later ones.
/// Name resolution reports a bare `Error` before the compiler can say which trait declares it, so
/// the requirement that names the trait is where the use is recognized. Returns whether one was
/// found.
#[cgp_fn]
#[uses(
    IsUnresolvedTypeAt,
    CanEditBuffer,
    CanHelpClass<UnimportedAbstractType>,
    CanPlanClass<UnimportedAbstractType>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
pub fn convert_unresolved_type(
    &mut self,
    unimported: &UnimportedAbstractType,
    bare_uses: &[ByteRange],
) -> bool {
    let is_use = |diag: &Diagnostic| Self::is_unresolved_type_at(diag, bare_uses);
    let reshape: Reshape = self.reshape_class(unimported);
    self.reshape_first(&is_use, reshape).is_some()
}
