//! The stages for a wiring name that the compiler reports after name resolution, and for what a
//! wrong name leads to.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadUnprovableRequirements, HasDiagnosticType, HasFactCx, HasReshapeType,
    ReshapeBesideFix, ReshapeOf, Stage, StageComponent, Suggestion,
};
use cgp::prelude::*;

use crate::{
    ClassifyConsumerTraitAsKey, ClassifyDerivedComponentName, ConsumerTraitAsKey,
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

/// The provider headers whose derived name is reported.
#[cgp_auto_getter]
#[use_type(HasDefIdType.DefId)]
pub trait HasReportedHeaders {
    /// The impls of the headers, in the order reported.
    fn reported_headers(&mut self) -> &mut Vec<DefId>;
}

/// Rewords the error on a `#[cgp_impl]` or `#[cgp_provider]` header whose derived name resolves to
/// the wrong thing: to the component's key without the parameters that it takes, or to another
/// struct. The reshape names the key in the attribute, with the header's arguments.
///
/// For a struct without its arguments rustc gives an `E0107`, which suggests adding them to the
/// trait's name, where they do not reach the key. For another struct it gives an `E0277`, which
/// says that the provider lacks the `IsProviderFor` impl for the real key. A struct that is another
/// one and takes arguments gives both, and the second of the two is dropped.
#[cgp_impl(new DerivedComponentNameStage)]
#[uses(CanReadDiagnostic, HasReportedHeaders, CanPlanClass<DerivedComponentName>)]
#[use_type(
    HasDiagnosticType.Diagnostic,
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasReshapeType.{Reshape, open Suggestion},
)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyDerivedComponentName
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>
                        + HasReshapeType<Suggestion = Suggestion>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if !matches!(Self::code(diag), Some(107 | 277)) {
            return None;
        }
        let caret = Self::primary_span(diag)?;
        let message = Self::main_message(diag)?;
        let (header, name, fix) = self
            .fact_cx(handle?)
            .classify_derived_component_name(caret, message)?;
        let reported = self.reported_headers();
        if reported.contains(&header) {
            return Some(Claim::Drop);
        }
        reported.push(header);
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
