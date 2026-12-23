//! The stage for a provider header whose derived component lacks the parameters its key takes.

use cargo_cgp_error_processing::{Claim, ClassPlan, SpanPolicy, UnresolvedWiringName};
use rustc_errors::DiagInner;
use rustc_errors::codes::E0107;
use rustc_middle::ty::TyCtxt;

use crate::detect;
use crate::emitter::edit::main_message_text;
use crate::emitter::pipeline::Reshape;

/// Reword the `E0107` a `#[cgp_impl]` or `#[cgp_provider]` header gives when its component's key
/// takes parameters, as `name: AreaCalculatorComponent<Shape>` declares, and the header derives the
/// key without them. rustc suggests adding the argument to the trait's name, which does not reach
/// the key; the reshape names the key with the header's arguments in the attribute. The message
/// must name the derived key, ``missing generics for struct `AreaCalculatorComponent` ``, so an arity
/// mistake in the header's own trait arguments, reported at the same name, keeps rustc's error. It
/// is then confirmed structurally: the caret is a provider header's trait name, and that trait's
/// component is the derived name with parameters of its own.
pub fn derived_component_without_args(
    tcx: Option<TyCtxt<'_>>,
    diag: &DiagInner,
) -> Option<Claim<Reshape>> {
    if diag.code != Some(E0107) {
        return None;
    }
    let (tcx, primary_span) = (tcx?, diag.span.primary_span()?);
    let header = detect::provider_header_at(tcx, primary_span)?;
    let derived = header.derived();
    let names_derived = main_message_text(diag)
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
        Some(fix) => Reshape::new(
            ClassPlan::unresolved_wiring_name_beside_fix(&name),
            SpanPolicy::Primary,
        )
        .with_fix(Some(fix)),
        None => Reshape::new(
            ClassPlan::unresolved_wiring_name(&name),
            SpanPolicy::Primary,
        ),
    };
    Some(Claim::Take(reshape))
}
