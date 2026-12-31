//! The `help`s of the causes in a bound.

use cargo_cgp_bounds::{
    AssocTypeMismatch, Bound, BoundHint, DispatchMismatchOwner, UnboundedParameter,
};
use cargo_cgp_partial::{PartialKind, PartialValue};

use super::support::{Leaf, app_cause, dependency_tree_leaf, fix_help_messages};

// Property: an unbounded type parameter gets the `help` naming the bound to add (the error-code
//   catalog's `CGP-E129`) exactly when the item can write that bound, and its sentence does not
//   depend on it.
#[test]
fn an_unbounded_parameter_names_a_bound_that_can_be_written() {
    let help = "add the bound `Context: CanGreet` to `run`";
    for (bound, helps) in [(Some("Context: CanGreet"), vec![help]), (None, vec![])] {
        let leaf = Leaf::UnboundedParameter(UnboundedParameter {
            param: "Context".to_owned(),
            trait_name: "CanGreet".to_owned(),
            item: "run".to_owned(),
            bound: bound.map(str::to_owned),
        });
        assert_eq!(
            dependency_tree_leaf(&leaf),
            "[CGP-E129] the type parameter `Context` of `run` is not bounded by `CanGreet`"
        );
        assert_eq!(fix_help_messages(&[app_cause(leaf)]), helps);
    }
}

fn dispatched_mismatch(owner: &str, dispatch: Option<DispatchMismatchOwner>) -> Leaf {
    Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: "Summary".to_owned(),
        trait_name: "Summarizer".to_owned(),
        owner: owner.to_owned(),
        expected: "String".to_owned(),
        expected_normalized: None,
        actual: "u32".to_owned(),
        component: None,
        dispatch,
    })
}

// Property: an associated type that a dispatched variant gives differently gets the `help` that
//   dispatch takes the type from the first variant, naming the variant's provider or the payload's
//   impl. One outside a dispatch gets none, also where a component gives the type (the error-code
//   catalog's `CGP-E116`).
// Concern: a help to wire the component by its key would conflict with a namespace that redirects
//   the key.
// Handled: the headline states both types, and no help names an entry.
#[test]
fn a_dispatched_variant_type_mismatch_names_what_gives_the_type() {
    assert_eq!(
        fix_help_messages(&[app_cause(dispatched_mismatch(
            "SummarizePen",
            Some(DispatchMismatchOwner::Provider)
        ))]),
        vec![
            "dispatch takes `Summary` from the first variant, so make `SummarizePen` give `String`"
                .to_owned()
        ]
    );
    assert_eq!(
        fix_help_messages(&[app_cause(dispatched_mismatch(
            "Square",
            Some(DispatchMismatchOwner::PayloadImpl)
        ))]),
        vec!["dispatch takes `Summary` from the first variant, so make `Square`'s impl of `Summarizer` give `String`"
            .to_owned()]
    );
    assert!(fix_help_messages(&[app_cause(dispatched_mismatch("Feed", None))]).is_empty());
    let abstract_type = Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: "Name".to_owned(),
        trait_name: "HasNameType".to_owned(),
        owner: "App".to_owned(),
        expected: "u32".to_owned(),
        expected_normalized: None,
        actual: "String".to_owned(),
        component: Some("NameTypeProviderComponent".to_owned()),
        dispatch: None,
    });
    assert!(fix_help_messages(&[app_cause(abstract_type)]).is_empty());
    // A requirement that projects through the wiring is named by the type it reduces to, since the
    // `help` prescribes an edit.
    let projected = Leaf::AssocTypeMismatch(AssocTypeMismatch {
        assoc: "Summary".to_owned(),
        trait_name: "Summarizer".to_owned(),
        owner: "SummarizePen".to_owned(),
        expected: "Tx<<App as HasDbType>::Db>".to_owned(),
        expected_normalized: Some("Tx<Postgres>".to_owned()),
        actual: "u32".to_owned(),
        component: None,
        dispatch: Some(DispatchMismatchOwner::Provider),
    });
    assert_eq!(
        fix_help_messages(&[app_cause(projected)]),
        vec!["dispatch takes `Summary` from the first variant, so make `SummarizePen` give `Tx<Postgres>`"
            .to_owned()]
    );
}

// Property: a payload that is wired to `UseDispatch`, with or without an inner provider of its own,
//   gets no `help`. A provider whose name only starts like it keeps its own.
// Concern: no program can make `UseDispatch` give another type, since that comes from the payload's
//   own first variant.
// Handled: the owner's name decides, and the message still names it.
#[test]
fn a_payload_that_is_dispatched_again_has_no_help() {
    for (owner, count) in [
        ("UseDispatch", 0),
        ("UseDispatch<SummarizeAll>", 0),
        ("UseDispatchLog", 1),
    ] {
        let leaf = dispatched_mismatch(owner, Some(DispatchMismatchOwner::Provider));
        assert_eq!(
            fix_help_messages(&[app_cause(leaf)]).len(),
            count,
            "{owner}"
        );
    }
}

fn dyn_bound(hint: BoundHint) -> Leaf {
    Leaf::Bound(Bound {
        summary: "dyn CanGreet: DynGreeter<App>".to_owned(),
        fix: Some(hint),
    })
}

// Property: a `UseDyn` component's bound on its field's value gets the `help` that names the
//   generated trait the field must hold, or on a partial context the `help` that dyn providers are
//   not supported there, and an ordinary bound without the hint gets none (the error-code catalog's
//   `CGP-E117`).
#[test]
fn a_use_dyn_field_bound_names_what_the_field_must_hold() {
    assert_eq!(
        fix_help_messages(&[app_cause(dyn_bound(BoundHint::DynField {
            field: "greeter".to_owned(),
            dyn_trait: "DynGreeter<App>".to_owned(),
            consumer: "CanGreet".to_owned(),
        }))]),
        vec!["the field `greeter` must hold `dyn DynGreeter<App>`, the trait `#[derive_dyn]` generates for `CanGreet`"
            .to_owned()]
    );
    let builder = PartialValue {
        kind: PartialKind::Builder,
        target: "Service".to_owned(),
        marked: vec!["greeter".to_owned()],
        optional: Vec::new(),
    };
    assert_eq!(
        fix_help_messages(&[app_cause(dyn_bound(BoundHint::DynOnPartial { context: builder }))]),
        vec!["dyn providers are not supported on a partial context, such as the builder of `Service` with `greeter` set"
            .to_owned()]
    );
    let plain = Leaf::Bound(Bound {
        summary: "f64: Eq".to_owned(),
        fix: None,
    });
    assert!(fix_help_messages(&[app_cause(plain)]).is_empty());
}
