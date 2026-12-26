//! The stages for a wiring name that the compiler reports after name resolution, and for what a
//! wrong name leads to.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadUnprovableRequirements, HasDiagnosticType, HasFactCx, HasReshapeType,
    ReshapeBesideFix, ReshapeOf, Stage, StageComponent, Suggestion,
};
use cgp::prelude::*;

use crate::{
    ClassifyConsumerTraitAsKey, ClassifyDerivedComponentWithoutArgs, ConsumerTraitAsKey,
    DerivedComponentName, is_unresolved_wiring_overflow,
};

/// Rewords the `E0782` a consumer trait as a wiring key produces. rustc reports a trait where a
/// type belongs and suggests `dyn`; the reshape names the component the key should be.
#[cgp_impl(new ConsumerTraitAsKeyStage)]
#[uses(CanReadDiagnostic, CanPlanClass<ConsumerTraitAsKey>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyConsumerTraitAsKey + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(782) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let name = self
            .fact_cx(handle?)
            .classify_consumer_trait_as_key(caret)?;
        Some(Claim::Take(self.reshape_of(&name)))
    }
}

/// Rewords the `E0107` a `#[cgp_impl]` or `#[cgp_provider]` header gives when its component's key
/// takes parameters, as `name: AreaCalculatorComponent<Shape>` declares, and the header derives the
/// key without them. rustc suggests adding the argument to the trait's name, which does not reach
/// the key; the reshape names the key with the header's arguments in the attribute. The message
/// must name the derived key, ``missing generics for struct `AreaCalculatorComponent` ``, so an
/// arity mistake in the header's own trait arguments, reported at the same name, keeps rustc's
/// error. It is then confirmed structurally: the caret is a provider header's trait name, and that
/// trait's component is the derived name with parameters of its own.
#[cgp_impl(new DerivedComponentWithoutArgsStage)]
#[uses(CanReadDiagnostic, CanPlanClass<DerivedComponentName>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.{Reshape, open Suggestion})]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyDerivedComponentWithoutArgs
                        + HasSpanType<Span = Span>
                        + HasReshapeType<Suggestion = Suggestion>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(107) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let message = Self::main_message(diag)?;
        let (name, fix) = self
            .fact_cx(handle?)
            .classify_derived_component_without_args(caret, message)?;
        Some(Claim::Take(match fix {
            Some(fix) => self.reshape_beside_fix(&name, fix),
            None => self.reshape_of(&name),
        }))
    }
}

/// Drops an `E0275` overflow on a requirement that a wiring entry with an unresolved key or value
/// left unprovable, which the name-resolution pass recorded, since the entry's own error, already
/// reported at the name, explains it.
///
/// The stage runs before the walk that finds a cycle. So the pass does not record the component of
/// a wrong key when another entry of the context wires it, since that entry can hold a cycle.
#[cgp_impl(new UnresolvedWiringOverflowStage)]
#[uses(CanReadDiagnostic, CanReadUnprovableRequirements)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        // The recorded requirements are copied out only for an overflow.
        if Self::code(diag) != Some(275) {
            return None;
        }
        let message = Self::main_message(diag)?;
        is_unresolved_wiring_overflow(message, &self.unprovable_requirements())
            .then_some(Claim::Drop)
    }
}
