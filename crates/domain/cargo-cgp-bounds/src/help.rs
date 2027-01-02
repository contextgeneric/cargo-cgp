//! Helping with the causes in a bound.

use cargo_cgp_cause::{CauseHelper, CauseHelperComponent, Help};
use cargo_cgp_item_names::USE_DISPATCH_TYPE;
use cgp::prelude::*;

use crate::{AssocTypeMismatch, Bound, BoundHint, DispatchMismatchOwner, UnboundedParameter};

/// Helps with a type parameter that lacks the bound a call needs, where the item can write it.
#[cgp_impl(new HelpUnboundedParameter)]
impl CauseHelper<UnboundedParameter> {
    fn cause_helps(&self, cause: &UnboundedParameter) -> Vec<Help> {
        let bound = cause.bound.iter();
        let help = |bound| Help::Whole(format!("add the bound `{bound}` to `{}`", cause.item));
        bound.map(help).collect()
    }
}

/// Helps with an associated type of another type than the required one.
#[cgp_impl(new HelpAssocTypeMismatch)]
impl CauseHelper<AssocTypeMismatch> {
    fn cause_helps(&self, cause: &AssocTypeMismatch) -> Vec<Help> {
        dispatch_mismatch_help(cause)
            .map(Help::Whole)
            .into_iter()
            .collect()
    }
}

/// Helps with an ordinary bound that a `UseDyn` component puts on its field's value.
#[cgp_impl(new HelpBound)]
impl CauseHelper<Bound> {
    fn cause_helps(&self, cause: &Bound) -> Vec<Help> {
        let hint = cause.fix.iter();
        hint.map(|hint| Help::Whole(bound_help(hint))).collect()
    }
}

/// The `help` for a bound that a `UseDyn` component puts on its field's value: the trait object the
/// field must hold, or, on a partial context, that dyn providers are not supported there.
fn bound_help(hint: &BoundHint) -> String {
    match hint {
        BoundHint::DynField {
            field,
            dyn_trait,
            consumer,
        } => format!(
            "the field `{field}` must hold `dyn {dyn_trait}`, the trait `#[derive_dyn]` generates for `{consumer}`"
        ),
        BoundHint::DynOnPartial { context } => format!(
            "dyn providers are not supported on a partial context, such as {}",
            context.describe()
        ),
    }
}

/// The `help` for an associated type that a dispatched variant gives differently: dispatch takes
/// the type from the first variant, so the variant's provider or the payload's impl must give it.
///
/// There is none for a payload that is wired to `UseDispatch` like the enum that holds it. The
/// provider of the payload's own first variant gives the type then, and the mismatch does not name
/// it.
fn dispatch_mismatch_help(mismatch: &AssocTypeMismatch) -> Option<String> {
    let AssocTypeMismatch {
        assoc,
        trait_name,
        owner,
        expected,
        expected_normalized,
        dispatch: Some(kind),
        ..
    } = mismatch
    else {
        return None;
    };
    if owner.split('<').next() == Some(USE_DISPATCH_TYPE) {
        return None;
    }
    let required = expected_normalized.as_deref().unwrap_or(expected);
    let giver = match kind {
        DispatchMismatchOwner::Provider => format!("`{owner}`"),
        DispatchMismatchOwner::PayloadImpl => format!("`{owner}`'s impl of `{trait_name}`"),
    };
    Some(format!(
        "dispatch takes `{assoc}` from the first variant, so make {giver} give `{required}`"
    ))
}
