//! Helping with the causes in a bound.

use cgp::prelude::*;

use crate::diagnosis::cause::{CauseHelper, CauseHelperComponent};
use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, BoundHint, DispatchMismatchOwner, UnboundedParameter,
};
use crate::diagnosis::wording::{Grouped, Help};

/// Helps with a type parameter that lacks the bound a call needs.
#[cgp_impl(new HelpUnboundedParameter)]
impl CauseHelper<UnboundedParameter> {
    fn cause_helps(&self, cause: &UnboundedParameter) -> Vec<Help> {
        vec![Help::Whole(format!(
            "add the bound `{}: {}` to `{}`",
            cause.param, cause.trait_name, cause.item
        ))]
    }

    fn shared_lead(&self, _cause: &UnboundedParameter) -> Option<Grouped> {
        None
    }
}

/// Helps with an associated type of another type than the required one.
#[cgp_impl(new HelpAssocTypeMismatch)]
impl CauseHelper<AssocTypeMismatch> {
    fn cause_helps(&self, cause: &AssocTypeMismatch) -> Vec<Help> {
        let wiring = assoc_mismatch_help(cause).map(Help::Whole);
        let dispatch = dispatch_mismatch_help(cause).map(Help::Whole);
        wiring.into_iter().chain(dispatch).collect()
    }

    fn shared_lead(&self, _cause: &AssocTypeMismatch) -> Option<Grouped> {
        None
    }
}

/// Helps with an ordinary bound that a `UseDyn` component puts on its field's value.
#[cgp_impl(new HelpBound)]
impl CauseHelper<Bound> {
    fn cause_helps(&self, cause: &Bound) -> Vec<Help> {
        let hint = cause.fix.iter();
        hint.map(|hint| Help::Whole(bound_help(hint))).collect()
    }

    fn shared_lead(&self, _cause: &Bound) -> Option<Grouped> {
        None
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

/// The `help` for an abstract-type mismatch, naming the two ways to reconcile the two sides: bind
/// the component to the type the provider requires, or relax the provider to work with the one the
/// context supplies. Only a CGP abstract-type component earns a `help`: its concrete type is a
/// wiring choice, so there is a specific entry to change (`UseType<T>`, the provider
/// [`#[cgp_type]`](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/reference/macros/cgp_type.md)
/// generates for exactly this). An ordinary trait's associated type is fixed by whatever impl
/// supplies it, with no wiring entry to name, so it gets none.
fn assoc_mismatch_help(mismatch: &AssocTypeMismatch) -> Option<String> {
    let AssocTypeMismatch {
        owner,
        expected,
        expected_normalized,
        actual,
        component: Some(component),
        ..
    } = mismatch
    else {
        return None;
    };
    // Unlike the header and the leaf, which *describe* the requirement and so lead with the
    // projection that names where it comes from, this `help` prescribes an edit the reader is meant
    // to type, so it takes the reduced form when there is one. `UseType<Tx<Postgres>>` is a wiring
    // entry; `UseType<Tx<<App as HasDbType>::Db>>` restates the requirement and leaves the reader
    // to reduce it.
    let required = expected_normalized.as_deref().unwrap_or(expected);
    Some(format!(
        "wire `{component}` to `UseType<{required}>` in the wiring for `{owner}`, or change the provider to work with `{actual}`"
    ))
}

/// The `help` for an associated type that a dispatched variant gives differently: dispatch takes
/// the type from the first variant, so the variant's provider or the payload's impl must give it.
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
    let required = expected_normalized.as_deref().unwrap_or(expected);
    let giver = match kind {
        DispatchMismatchOwner::Provider => format!("`{owner}`"),
        DispatchMismatchOwner::PayloadImpl => format!("`{owner}`'s impl of `{trait_name}`"),
    };
    Some(format!(
        "dispatch takes `{assoc}` from the first variant, so make {giver} give `{required}`"
    ))
}
