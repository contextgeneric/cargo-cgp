//! Deciding whether a failed check names no parameters for a component that takes some.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_facts::{CanPrintTyByOwnName, CanReadSourceText, HasSpanType};
use cgp::prelude::*;

use crate::{
    CanFindCheckImpls, CanListPassingParams, CanRecognizeParameterizedComponent,
    CheckAtUnitParameters, CheckForm, CheckImpl, HasCheckImplType,
};

/// The check entry at `caret` that names no parameters for a component that takes some, or `None`
/// when the failed check there is not such an entry, which leaves the diagnostic to the later
/// stages. An entry without parameters stands alone at its key, so the first check there is read.
///
/// The check macros check an entry without parameters at the unit parameters `()`. A provider
/// written for particular parameters does not serve those, so the check fails with an `E0277` that
/// reads as if the provider were broken.
///
/// Postcondition: the mistake offers one or more parameters, and the context passes the check at
/// each, lifetimes apart. They are listed once each, by how they read, in the order that the
/// compiler gives their impls. Without any, the parameters are not known to be what the entry
/// lacks, so the answer is `None`. A check trait that no macro wrote is read as one of
/// `check_components!`.
#[cgp_fn]
#[uses(
    CanFindCheckImpls,
    CanRecognizeParameterizedComponent,
    CanListPassingParams,
    CanPrintTyByOwnName,
    CanReadSourceText
)]
#[use_type(HasSpanType.Span, HasCheckImplType.{open CheckImpl})]
pub fn classify_check_at_unit_parameters(&self, caret: Span) -> Option<CheckAtUnitParameters> {
    let check: CheckImpl = self.check_impls_at(caret).into_iter().next()?;
    if check.params.is_some() || !self.takes_params(check.component) {
        return None;
    }
    let mut parameters = Vec::new();
    for params in self.passing_params(&check) {
        let written = self.print_ty_by_own_name(params);
        if !parameters.contains(&written) {
            parameters.push(written);
        }
    }
    if parameters.is_empty() {
        return None;
    }
    Some(CheckAtUnitParameters {
        context: self.print_ty_by_own_name(check.context),
        entry: self.source_text(caret)?,
        parameters,
        form: check.form.unwrap_or(CheckForm::CheckComponents),
    })
}
