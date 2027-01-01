//! The stages for a wiring name that the compiler reports after name resolution, and for what a
//! wrong name leads to.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_signals::unmet_bound_in_text;
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadEarlyHeaders, CanReadUnprovableRequirements, HasDiagnosticType,
    HasFactCx, HasReshapeType, ReshapeClass, Stage, StageComponent,
};
use cargo_cgp_trait_misuse::{HasMissingMarkerImpls, MissingMarkerImpl, remember_missing_marker};
use cgp::prelude::*;

use crate::{
    CanListParamNames, ClassifyConsumerTraitAsKey, ClassifyDerivedComponentName,
    ClassifyStatementKey, ConsumerTraitAsKey, StatementKeyError, StatementOnOtherKey,
    UnresolvedWiringName, is_statement_guard_text, is_unmarked_provider_text,
    is_unresolved_wiring_overflow,
};

/// Rewords the error on a `type` statement that names something else than the key of an abstract
/// type: the `E0277` of the bound that the macro writes for the key, or the `E0782` of a trait.
///
/// Any other `E0277` on that key is dropped. `delegate_and_check_components!` gives one, since its
/// check of the key fails as well.
#[cgp_impl(new StatementOnOtherKeyStage)]
#[uses(CanReadDiagnostic, CanHelpClass<StatementOnOtherKey>, CanPlanClass<StatementOnOtherKey>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyStatementKey + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        let error = match Self::code(diag)? {
            782 => StatementKeyError::WrongKey,
            277 if Self::main_message(diag).is_some_and(is_statement_guard_text) => {
                StatementKeyError::WrongKey
            }
            277 => StatementKeyError::Requirement,
            _ => return None,
        };
        let caret = Self::primary_span(diag)?;
        match self.fact_cx(handle?).classify_statement_key(caret, error)? {
            Claim::Take(mistake) => Some(Claim::Take(self.reshape_class(&mistake))),
            Claim::Drop => Some(Claim::Drop),
        }
    }
}

/// Rewords the `E0782` a consumer trait as a wiring key produces. rustc reports a trait where a
/// type belongs and suggests `dyn`; the reshape names the component the key should be.
#[cgp_impl(new ConsumerTraitAsKeyStage)]
#[uses(CanReadDiagnostic, CanHelpClass<ConsumerTraitAsKey>, CanPlanClass<ConsumerTraitAsKey>)]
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
        Some(Claim::Take(self.reshape_class(&name)))
    }
}

/// The provider headers whose derived name a stage reported.
#[cgp_auto_getter]
#[use_type(HasDefIdType.DefId)]
pub trait HasReportedHeaders {
    /// The impls of the headers, in the order reported.
    fn reported_headers(&mut self) -> &mut Vec<DefId>;
}

/// Rewords the error on a `#[cgp_impl]` or `#[cgp_provider]` header whose derived name resolves to
/// the wrong thing: to the component's key without the parameters that it takes, or to another
/// struct. The reshape names the key in the attribute, with the header's arguments, or says that
/// the key is private in its crate, where no attribute can name it.
///
/// For a struct without its arguments rustc gives an `E0107`, which suggests adding them to the
/// trait's name, where they do not reach the key. For another struct it gives an `E0277`, which
/// says that the provider lacks the `IsProviderFor` impl for the real key. A struct that is another
/// one and takes arguments gives both, and the second of the two is dropped. For a struct without
/// its lifetimes it gives an `E0726` before the analysis, which the pass over those errors reports
/// ([`PlanElidedLifetimes`](crate::PlanElidedLifetimes)). Both errors on such a header are dropped
/// ([`CanReadEarlyHeaders`]).
///
/// The `E0277` names the `IsProviderFor` impl that the right key would give the provider. The stage
/// remembers it before any diagnostic is transformed, beside the impls that a missing macro leaves
/// out ([`HasMissingMarkerImpls`]). A check that lacks this impl alone is then known as the same
/// mistake ([`FollowsFromMissingMacro`](cargo_cgp_trait_misuse::FollowsFromMissingMacro)).
#[cgp_impl(new DerivedComponentNameStage)]
#[uses(
    DetectDerivedName<Handle>,
    HasReportedHeaders,
    CanReadEarlyHeaders,
    HasMissingMarkerImpls,
    CanHelpClass<UnresolvedWiringName>,
    CanPlanClass<UnresolvedWiringName>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn collect_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) {
        if let Some(missing) = self
            .detect_derived_name(handle, diag)
            .and_then(|found| found.missing)
        {
            remember_missing_marker(self.missing_marker_impls(), missing);
        }
    }

    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        let DetectedDerivedName {
            header,
            mistake,
            missing,
        } = self.detect_derived_name(handle, diag)?;
        if let Some(missing) = missing {
            remember_missing_marker(self.missing_marker_impls(), missing);
        }
        if self.early_headers().contains(&header) {
            return Some(Claim::Drop);
        }
        let reported = self.reported_headers();
        if reported.contains(&header) {
            return Some(Claim::Drop);
        }
        reported.push(header);
        Some(Claim::Take(self.reshape_class(&mistake)))
    }
}

/// A header whose derived name is wrong, as an error shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedDerivedName<DefId> {
    /// The impl of the header.
    pub header: DefId,
    /// The mistake, worded into the report.
    pub mistake: UnresolvedWiringName,
    /// The `IsProviderFor` impl that the provider lacks, when the error is about it.
    pub missing: Option<MissingMarkerImpl>,
}

/// The header whose derived name `diag` reports: an `E0107` or an `E0277` on the header, confirmed
/// by [`ClassifyDerivedComponentName`].
#[cgp_fn]
#[uses(CanReadDiagnostic)]
#[use_type(
    HasDiagnosticType.Diagnostic,
    HasSpanType.Span,
    HasDefIdType.DefId,
)]
pub fn detect_derived_name<Handle>(
    &self,
    handle: Option<Handle>,
    diag: &Diagnostic,
) -> Option<DetectedDerivedName<DefId>>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyDerivedComponentName
                        + CanListParamNames
                        + HasSpanType<Span = Span>
                        + HasDefIdType<DefId = DefId>,
        >,
{
    if !matches!(Self::code(diag), Some(107 | 277)) {
        return None;
    }
    let caret = Self::primary_span(diag)?;
    let message = Self::main_message(diag)?;
    let cx = self.fact_cx(handle?);
    let (header, mistake) = cx.classify_derived_component_name(caret, message)?;
    let missing = unmet_bound_in_text(message)
        .filter(|_| is_unmarked_provider_text(message))
        .map(|bound| MissingMarkerImpl {
            bound: bound.to_owned(),
            params: cx.param_names(header),
        });
    Some(DetectedDerivedName {
        header,
        mistake,
        missing,
    })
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
