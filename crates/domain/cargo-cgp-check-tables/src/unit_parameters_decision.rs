//! Deciding whether a failed check names no parameters for a component that takes some.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_facts::{
    CanPrintTyByOwnName, CanPrintTyWithLifetimes, CanReadSourceText, HasDefIdType, HasSpanType,
};
use cgp::prelude::*;

use crate::unmet_requirement::is_for_context;
use crate::{
    CanFindCheckImpls, CanListPassingParams, CanRecognizeParameterizedComponent,
    CheckAtUnitParameters, CheckImpl, HasCheckImplType,
};

/// The check entry at `caret` that names no parameters for a component that takes some, with the
/// check trait of its table, or `None` when the failed check there is not such an entry, which
/// leaves the diagnostic to the later stages.
///
/// An entry without parameters stands alone at its key, unless one macro of the program writes the
/// tables of several contexts. The context of `unmet`, the requirement that the message says is not
/// met, then picks the check, and without one the answer is `None`.
///
/// The check macros check an entry without parameters at the unit parameters `()`. A provider
/// written for particular parameters does not serve those, so the check fails with an `E0277` that
/// reads as if the provider were broken.
///
/// Postcondition: the mistake offers one or more parameters, and the context passes the check at
/// each, lifetimes apart. They are listed once each, by how they read, in the order that the
/// compiler gives their impls. Without any, the parameters are not known to be what the entry
/// lacks, so the answer is `None`. It is `None` too for a check that the program writes by hand,
/// which has no entry to correct.
#[cgp_fn]
#[uses(
    CanFindCheckImpls,
    CanRecognizeParameterizedComponent,
    CanListPassingParams,
    CanPrintTyByOwnName,
    CanPrintTyWithLifetimes,
    CanReadSourceText
)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId, HasCheckImplType.{open CheckImpl})]
pub fn classify_check_at_unit_parameters(
    &self,
    caret: Span,
    unmet: Option<&str>,
) -> Option<(DefId, CheckAtUnitParameters)> {
    let checks: Vec<CheckImpl> = self.check_impls_at(caret);
    let is_unmet = |check: &&CheckImpl| {
        let context = self.print_ty_with_lifetimes(check.context);
        unmet.is_some_and(|unmet| is_for_context(unmet, &context))
    };
    let check = match checks.as_slice() {
        [check] => check,
        several => several.iter().find(is_unmet)?,
    };
    if check.params.is_some() || !self.takes_params(check.component) {
        return None;
    }
    let form = check.form.clone()?;
    let mut parameters = Vec::new();
    for params in self.passing_params(check) {
        let written = self.print_ty_by_own_name(params);
        if !parameters.contains(&written) {
            parameters.push(written);
        }
    }
    if parameters.is_empty() {
        return None;
    }
    let mistake = CheckAtUnitParameters {
        context: self.print_ty_by_own_name(check.context),
        entry: self.source_text(caret)?,
        parameters,
        form,
    };
    Some((check.check_trait, mistake))
}
