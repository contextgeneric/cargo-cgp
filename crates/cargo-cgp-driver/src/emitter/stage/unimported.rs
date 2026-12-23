//! The stages for an abstract type used without `#[use_type]`, and for a requirement a provider
//! does not declare, which share the record of the types already reported.

use cargo_cgp_error_processing::{
    Claim, ClassPlan, SpanPolicy, UndeclaredRequirement, UnimportedAbstractType,
    unresolved_type_name,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::config::CGP_IMPL_CONTEXT_PARAM;
use crate::detect::{self, DetectedUndeclaredRequirement, DetectedUnimportedAbstractType};
use crate::emitter::pipeline::{
    CanEditBuffer, CanReadArgument, CanReadDiagnostic, HasDiagnosticType, HasReshapeType,
    HasSpanType, Stage, StageComponent,
};

/// An abstract type reported as used but not imported: the trait declaring it, the generated item
/// the use sits in, and the use's caret. A later report of the same type is the same mistake when
/// it shares the item (a second use) or the caret (one signature the macro copied into two items).
pub struct UnimportedReport {
    /// The trait declaring the abstract type.
    pub trait_did: DefId,
    /// The generated item the use sits in.
    pub item: DefId,
    /// The use's caret.
    pub span: Span,
}

/// The memory that the unimported abstract type's and the undeclared requirement's stages share.
#[derive(Default)]
pub struct UnimportedMemory {
    /// The abstract types reported as used but not imported.
    pub reported: Vec<UnimportedReport>,
    /// The provider impls reported for a requirement they do not declare.
    pub requirement_impls: Vec<DefId>,
    /// The abstract types the queue of `analysis` reports as used but not imported, collected
    /// before any of it is transformed, as the trait declaring each and the generated item its use
    /// sits in, so a requirement the import satisfies is left out whichever report comes first.
    pub collected: Vec<(DefId, DefId)>,
}

/// A context that holds the memory of the two stages.
#[cgp_auto_getter]
pub trait HasUnimportedMemory {
    /// The memory.
    fn unimported_memory(&mut self) -> &mut UnimportedMemory;
}

/// Rewords the `E0220` an abstract type used without its `#[use_type(…)]` import produces on the
/// generated context, naming the type and carrying the import, once per mistake.
///
/// The stage collects the type before any diagnostic is transformed, so
/// [`UndeclaredRequirementStage`] leaves out the requirement its import satisfies even when the
/// requirement's `E0277` comes first.
#[cgp_impl(new UnimportedAbstractTypeStage)]
#[uses(HasUnimportedMemory, CanReadDiagnostic, DetectUnimported)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn collect_stage(&mut self, tcx: Option<TyCtxt<'tcx>>, diag: &Diagnostic) {
        if let Some(detected) = Self::detect_unimported(tcx, diag) {
            self.unimported_memory()
                .collected
                .push((detected.trait_did, detected.item));
        }
    }

    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        let detected = Self::detect_unimported(tcx, diag)?;
        let span = Self::primary_span(diag)?;
        let reported = &mut self.unimported_memory().reported;
        let repeated = reported.iter().any(|report| {
            report.trait_did == detected.trait_did
                && (report.item == detected.item || report.span == span)
        });
        if repeated {
            return Some(Claim::Drop);
        }
        reported.push(UnimportedReport {
            trait_did: detected.trait_did,
            item: detected.item,
            span,
        });
        Some(Claim::Take(Self::new_reshape(
            ClassPlan::unimported_abstract_type(&detected.unimported),
            SpanPolicy::Primary,
        )))
    }
}

/// Rewords the first `E0277` on the generated `__Context__` that a `#[cgp_impl]` provider gets for
/// each requirement its provider trait places on the context and the provider does not declare,
/// naming the provider trait, the provider, and each declaration, and drops the rest. An abstract
/// type among them that the provider uses without importing is reported as that use instead:
/// through a report that [`UnimportedAbstractTypeStage`] already made or collected, or by
/// converting the name-resolution `E0425` of a bare use in the buffer. The caret moves to the
/// macro's call site, without rustc's note that the error originates in the macro.
#[cgp_impl(new UndeclaredRequirementStage)]
#[uses(HasUnimportedMemory, CanReadDiagnostic, ConvertUnresolvedAbstractType)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(277)
            || !Self::main_message(diag)
                .is_some_and(|text| text.contains(&format!("`{CGP_IMPL_CONTEXT_PARAM}: ")))
        {
            return None;
        }
        // The query runs before the buffer is read, so no query runs under the output's lock.
        let DetectedUndeclaredRequirement {
            requirement,
            impl_did,
            impl_span,
            traits,
        } = detect::detect_undeclared_requirement(tcx?, Self::primary_span(diag)?)?;
        let memory = self.unimported_memory();
        if memory.requirement_impls.contains(&impl_did) {
            return Some(Claim::Drop);
        }
        memory.requirement_impls.push(impl_did);
        let mut kept = Vec::new();
        for (required, (trait_did, type_name)) in requirement.requirements.into_iter().zip(traits) {
            let explained = type_name.is_some_and(|type_name| {
                let memory = self.unimported_memory();
                memory
                    .reported
                    .iter()
                    .any(|report| report.trait_did == trait_did && report.item == impl_did)
                    || memory.collected.contains(&(trait_did, impl_did))
                    || self.convert_unresolved_abstract_type(
                        UnimportedAbstractType {
                            type_name,
                            trait_name: required.bound.clone(),
                        },
                        trait_did,
                        impl_did,
                        impl_span,
                    )
            });
            if !explained {
                kept.push(required);
            }
        }
        if kept.is_empty() {
            return Some(Claim::Drop);
        }
        let requirement = UndeclaredRequirement {
            requirements: kept,
            ..requirement
        };
        Some(Claim::Take(Self::new_reshape(
            ClassPlan::undeclared_requirement(&requirement),
            SpanPolicy::PrimaryCallSite,
        )))
    }
}

/// Turn the buffered `E0425` "cannot find type" of `unimported` inside the provider impl at
/// `impl_span` into the `[CGP-E035]` report of the type, and drop the later ones for the same name
/// in the impl: name resolution reports a bare `Error` before the compiler can say which trait
/// declares it, so the requirement that names the trait is where the use is recognized. Returns
/// whether one was found.
#[cgp_fn]
#[uses(HasUnimportedMemory, CanReadDiagnostic, CanEditBuffer, HasReshapeType)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
pub fn convert_unresolved_abstract_type(
    &mut self,
    unimported: UnimportedAbstractType,
    trait_did: DefId,
    impl_did: DefId,
    impl_span: Span,
) -> bool {
    let is_use = |diag: &Diagnostic| {
        Self::code(diag) == Some(425)
            && Self::main_message(diag).and_then(unresolved_type_name)
                == Some(unimported.type_name.as_str())
            && Self::primary_span(diag).is_some_and(|span| impl_span.contains(span))
    };
    let reshape = Self::new_reshape(
        ClassPlan::unimported_abstract_type(&unimported),
        SpanPolicy::Primary,
    );
    let Some(span) = self.reshape_first(&is_use, reshape) else {
        return false;
    };
    self.unimported_memory().reported.push(UnimportedReport {
        trait_did,
        item: impl_did,
        span,
    });
    true
}

/// The abstract type `diag` reports as used without its `#[use_type(…)]` import: an `E0220` on the
/// generated context, whose type and context are read from the diagnostic's arguments, since its
/// main message is a Fluent one, confirmed by [`detect::detect_unimported_abstract_type`].
#[cgp_fn]
#[uses(CanReadDiagnostic, CanReadArgument)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
pub fn detect_unimported(
    tcx: Option<TyCtxt<'_>>,
    diag: &Diagnostic,
) -> Option<DetectedUnimportedAbstractType> {
    if Self::code(diag) != Some(220) || Self::argument(diag, "assoc_kind") != Some("type") {
        return None;
    }
    detect::detect_unimported_abstract_type(
        tcx?,
        Self::primary_span(diag)?,
        Self::argument(diag, "assoc_ident")?,
        Self::argument(diag, "qself")?,
    )
}
