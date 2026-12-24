//! What gives the associated type of a dispatched variant, over a program given as lists.

use cargo_cgp_bounds::DispatchMismatchOwner::{PayloadImpl, Provider};
use cargo_cgp_bounds::{CanFindDispatchedOwner as _, DispatchMismatchOwner, DispatchedOwner};

use super::fact_cx::TestTy::{self, Named, UseContext};
use super::fact_cx::{TestBound, TestFactCx, bound, provides};

/// The context of the searches.
const APP: TestTy = Named("App");

/// A provider of the program's own.
const PEN: TestTy = Named("SummarizePen");

/// A program where `Summarizer` is the provider trait of a component and `CanSummarize` its
/// consumer trait, `HasUnit` is dispatched by `#[cgp_auto_dispatch]`, and `Walk` is a walk.
fn program() -> TestFactCx {
    TestFactCx {
        walks: vec!["Walk"],
        auto_dispatched: vec!["HasUnit"],
        components: vec![("Summarizer", Some("CanSummarize"))],
        local: vec!["App", "SummarizePen", "Bundle"],
        ..TestFactCx::default()
    }
}

/// The step of the walk above a bound.
fn step() -> TestBound {
    bound(Named("Pens"), "Walk")
}

/// The bound that `ty` provides `Summarizer` for `App`.
fn summarizer(ty: TestTy) -> TestBound {
    provides(ty, "Summarizer", APP)
}

/// The owner `owner` of the kind `kind`, by its impl of `trait_did`.
fn owner(
    owner: TestTy,
    kind: DispatchMismatchOwner,
    trait_did: &'static str,
) -> Option<DispatchedOwner<TestFactCx>> {
    Some(DispatchedOwner::<TestFactCx> {
        owner,
        kind,
        trait_did,
    })
}

/// A program where each bound of `route` is the one bound of the impl for the bound before it,
/// from `UseContext` on.
fn routed(route: &[TestBound]) -> TestFactCx {
    let mut cx = program();
    let mut above = summarizer(UseContext);
    for &next in route {
        cx.impl_bounds.push((above, vec![next]));
        above = next;
    }
    cx
}

/// What the search from `UseContext` finds.
fn searched(cx: &TestFactCx) -> Option<DispatchedOwner<TestFactCx>> {
    cx.dispatched_owner(summarizer(UseContext), step())
}

// Property: a bound of a trait that `#[cgp_auto_dispatch]` dispatches names the type that it is on,
//   and a bound of a provider trait the provider, where that is not `UseContext`. A trait that is
//   both counts as a provider trait, and one that is neither has no owner.
#[test]
fn the_kind_of_the_trait_decides_the_owner() {
    let mut cx = program();
    let unit = |ty| cx.dispatched_owner(bound(ty, "HasUnit"), step());
    assert_eq!(
        unit(Named("Pen")),
        owner(Named("Pen"), PayloadImpl, "HasUnit")
    );
    assert_eq!(unit(UseContext), owner(UseContext, PayloadImpl, "HasUnit"));
    for ty in [Named("Pen"), UseContext] {
        assert_eq!(cx.dispatched_owner(bound(ty, "HasPlain"), step()), None);
    }
    let provider = owner(PEN, Provider, "Summarizer");
    assert_eq!(cx.dispatched_owner(summarizer(PEN), step()), provider);
    cx.auto_dispatched.push("Summarizer");
    assert_eq!(cx.dispatched_owner(summarizer(PEN), step()), provider);
}

// Property: nothing has an owner below an obligation of a trait that is no walk.
#[test]
fn a_bound_below_no_walk_has_no_owner() {
    let mut cx = routed(&[summarizer(PEN)]);
    cx.impls = vec![("Summarizer", "SummarizePen")];
    let above = bound(Named("Pens"), "HasUnit");
    for below in [
        bound(Named("Pen"), "HasUnit"),
        summarizer(PEN),
        summarizer(UseContext),
    ] {
        assert!(cx.dispatched_owner(below, step()).is_some(), "{below:?}");
        assert_eq!(cx.dispatched_owner(below, above), None, "{below:?}");
    }
}

// Property: the search passes the context's delegation and the table of an aggregate provider, and
//   ends at the provider with an impl of its own.
#[test]
fn a_search_ends_at_the_provider_that_is_wired() {
    let mut cx = routed(&[
        bound(APP, "CanSummarize"),
        summarizer(APP),
        summarizer(Named("Bundle")),
        summarizer(PEN),
    ]);
    cx.impls = vec![("Summarizer", "SummarizePen")];
    assert_eq!(searched(&cx), owner(PEN, Provider, "Summarizer"));
}

// Property: the search ends at the context where that implements the consumer trait itself.
#[test]
fn a_search_ends_at_a_context_with_an_impl_of_the_consumer_trait() {
    let mut cx = routed(&[bound(APP, "CanSummarize"), summarizer(PEN)]);
    cx.impls = vec![("CanSummarize", "App"), ("Summarizer", "SummarizePen")];
    assert_eq!(searched(&cx), owner(APP, PayloadImpl, "CanSummarize"));
}

// Property: an impl of the provider trait for the context, one of the consumer trait for another
//   type, one of another trait, and one for a type that the program does not define end no search.
#[test]
fn an_impl_that_gives_no_type_is_passed() {
    let foreign = Named("Vec");
    for (passed, own) in [
        (summarizer(APP), ("Summarizer", "App")),
        (bound(PEN, "CanSummarize"), ("CanSummarize", "SummarizePen")),
        (summarizer(PEN), ("CanSummarize", "SummarizePen")),
        (summarizer(foreign), ("Summarizer", "Vec")),
    ] {
        let mut cx = routed(&[passed, summarizer(Named("Bundle"))]);
        cx.impls = vec![own, ("Summarizer", "Bundle")];
        let expected = owner(Named("Bundle"), Provider, "Summarizer");
        assert_eq!(searched(&cx), expected, "past {passed:?}");
    }
}

// Property: a hop goes to the first bound on the component's traits that is another than the
//   current one, whatever other bounds the impl has.
#[test]
fn a_hop_follows_the_first_bound_of_the_component() {
    let mut cx = program();
    cx.impls = vec![("Summarizer", "SummarizePen"), ("Summarizer", "Bundle")];
    let bounds = vec![
        bound(PEN, "Clone"),
        summarizer(UseContext),
        summarizer(PEN),
        summarizer(Named("Bundle")),
    ];
    cx.impl_bounds = vec![(summarizer(UseContext), bounds)];
    assert_eq!(searched(&cx), owner(PEN, Provider, "Summarizer"));
}

// Property: a search finds nothing where no impl matches, where the impl asks for no trait of the
//   component, and where the trait takes no context.
#[test]
fn a_search_that_leads_nowhere_finds_nothing() {
    assert_eq!(searched(&program()), None);
    assert_eq!(searched(&routed(&[bound(APP, "Clone")])), None);
    let cx = routed(&[summarizer(PEN)]);
    let without_context = bound(UseContext, "Summarizer");
    assert_eq!(cx.dispatched_owner(without_context, step()), None);
}

// Property: a component without a consumer trait is searched by its provider trait alone.
#[test]
fn a_component_without_a_consumer_trait_is_searched() {
    let mut cx = routed(&[summarizer(PEN)]);
    cx.components = vec![("Summarizer", None)];
    cx.impls = vec![("Summarizer", "SummarizePen")];
    assert_eq!(searched(&cx), owner(PEN, Provider, "Summarizer"));
}

// Concern: a payload that is wired back to the context has a search without an end.
// Handled: the search follows eight impls, which still reach a provider at the eighth, and then
//   finds nothing.
#[test]
fn a_search_ends_after_eight_impls() {
    const TABLES: [&str; 8] = ["T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8"];
    let route = |tables: &[&'static str]| -> Vec<TestBound> {
        let tables = tables.iter().map(|&table| summarizer(Named(table)));
        tables.chain([summarizer(PEN)]).collect()
    };
    for (tables, expected) in [
        (&TABLES[..7], owner(PEN, Provider, "Summarizer")),
        (&TABLES[..], None),
    ] {
        let mut cx = routed(&route(tables));
        cx.impls = vec![("Summarizer", "SummarizePen")];
        assert_eq!(searched(&cx), expected, "past {} tables", tables.len());
    }
    let mut looped = routed(&[bound(APP, "CanSummarize"), summarizer(APP)]);
    let back = (summarizer(APP), vec![summarizer(UseContext)]);
    looped.impl_bounds.push(back);
    assert_eq!(searched(&looped), None);
}
