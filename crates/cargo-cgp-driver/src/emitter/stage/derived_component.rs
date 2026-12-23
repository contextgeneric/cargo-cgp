//! The stage for a provider header whose derived component lacks the parameters its key takes.

use cargo_cgp_error_processing::{Claim, ClassPlan, SpanPolicy, UnresolvedWiringName};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;
use crate::emitter::pipeline::{
    CanReadDiagnostic, HasDiagnosticType, HasReshapeType, HasSpanType, Stage, StageComponent,
    Suggestion,
};

/// Rewords the `E0107` a `#[cgp_impl]` or `#[cgp_provider]` header gives when its component's key
/// takes parameters, as `name: AreaCalculatorComponent<Shape>` declares, and the header derives the
/// key without them. rustc suggests adding the argument to the trait's name, which does not reach
/// the key; the reshape names the key with the header's arguments in the attribute. The message
/// must name the derived key, ``missing generics for struct `AreaCalculatorComponent` ``, so an
/// arity mistake in the header's own trait arguments, reported at the same name, keeps rustc's
/// error. It is then confirmed structurally: the caret is a provider header's trait name, and that
/// trait's component is the derived name with parameters of its own.
#[cgp_impl(new DerivedComponentWithoutArgsStage)]
#[uses(CanReadDiagnostic)]
#[use_type(
    HasDiagnosticType.Diagnostic,
    HasSpanType.{Span = Span},
    HasReshapeType.{Reshape, open Suggestion},
)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(107) {
            return None;
        }
        let (tcx, primary_span) = (tcx?, Self::primary_span(diag)?);
        let header = detect::provider_header_at(tcx, primary_span)?;
        let derived = header.derived();
        let names_derived = Self::main_message(diag)
            .is_some_and(|text| text == format!("missing generics for struct `{derived}`"));
        if !names_derived
            || tcx.item_name(header.marker).as_str() != derived
            || tcx.generics_of(header.marker).own_params.is_empty()
        {
            return None;
        }
        let name = detect::derived_component_name(tcx, &header)?;
        let name = UnresolvedWiringName::DerivedComponentName(name);
        let reshape = match detect::derived_component_fix(tcx, &header, primary_span) {
            Some(fix) => Self::new_reshape_with_fix(
                ClassPlan::unresolved_wiring_name_beside_fix(&name),
                SpanPolicy::Primary,
                fix,
            ),
            None => Self::new_reshape(
                ClassPlan::unresolved_wiring_name(&name),
                SpanPolicy::Primary,
            ),
        };
        Some(Claim::Take(reshape))
    }
}
