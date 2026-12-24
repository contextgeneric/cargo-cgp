//! The stage for a provider header whose derived component lacks the parameters its key takes.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeBesideFix, ReshapeOf,
    Stage, StageComponent, Suggestion,
};
use cargo_cgp_wiring_names::DerivedComponentName;
use cgp::prelude::*;

use crate::detect::ClassifyDerivedComponentWithoutArgs;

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
