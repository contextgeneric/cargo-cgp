//! From which requirement the reason of an overflow is looked for.

use cargo_cgp_cause::LeafTypeProviderComponent;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_handle::RustcFactTypes;
use cargo_cgp_rustc_overflow::{
    CanExplainOverflow as _, OverflowExplainerComponent, WalkFromCaret,
};
use cargo_cgp_rustc_testing::{trait_named, with_resolved_tcx};
use cargo_cgp_rustc_walk::WalkOverflow;
use cargo_cgp_walk::FingerprintTypeProviderComponent;
use cargo_cgp_wiring_overflow::{OverflowExplanation, OverflowReason, WiringOverflow};
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_hir::ExprKind;
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{PolyTraitClause, Ty, TyCtxt};
use rustc_span::Span;

/// A context whose walk names the requirement from which it starts as one that grows, with the
/// context where that is another type. A walk from `CanWave` ends without a cut.
#[derive(HasField)]
struct StartCx<'tcx> {
    tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> StartCx<'tcx> {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types: RustcFactTypes<'tcx>,
        LeafTypeProviderComponent: UseType<Leaf>,
        FingerprintTypeProviderComponent: UseType<Fingerprint>,
        OverflowExplainerComponent: WalkFromCaret,
    }
}

/// The reason that stands for a walk from `start`.
fn growing(start: &str) -> OverflowReason {
    OverflowReason::NeverResolves(WiringOverflow::Growing {
        larger: Some(start.to_owned()),
        growing: None,
    })
}

impl<'tcx> WalkOverflow<'tcx> for StartCx<'tcx> {
    fn walk_overflow(
        &self,
        top: PolyTraitClause<'tcx>,
        context: Ty<'tcx>,
    ) -> Option<OverflowReason> {
        let mut start = with_no_trimmed_paths!(top.to_string());
        if top.skip_binder().self_ty() != context {
            start = format!("{start} in {context}");
        }
        (!start.contains("CanWave")).then(|| growing(&start))
    }
}

const CALLS: &str = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Waver)]
    pub trait CanWave { fn wave(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    pub mod first {
        use cgp::prelude::*;
        #[cgp_component(Bower)]
        pub trait CanBow { fn bow(&self); }
        #[cgp_component(Pointer)]
        pub trait CanPoint<T> { fn point(&self, at: &T); }
    }
    pub mod second {
        use cgp::prelude::*;
        #[cgp_component(Bower)]
        pub trait CanBow { fn bow(&self); }
        #[cgp_component(Pointer)]
        pub trait CanPoint<T> { fn point(&self, at: &T); }
    }
    use second::{CanBow, CanPoint};
    pub struct App;
    pub struct Held<T>(pub T);
    check_components! { App { GreeterComponent } }
    pub fn run<T>(app: &App, held: &Held<T>) {
        app.wave();
        app.show(&1u8);
        app.print_name();
        app.bow();
        app.point(&1u8);
        held.greet();
    }
";

const TABLES: &str = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_type]
    pub trait HasItemType { type Item; }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    pub mod other {
        use cgp::prelude::*;
        #[cgp_component(NamePrinter)]
        pub trait PrintName { fn print(&self); }
    }
    pub struct Provider;
    pub struct App;
    delegate_components! { App { GreeterComponent: Provider } }
    pub struct Shop<T>(pub T);
    delegate_components! { <T> Shop<T> { GreeterComponent: Provider } }
    pub struct Pointer(pub App);
    check_components! { App { GreeterComponent } }
    check_components! { #[check_trait(CheckShows)] App { ShowerComponent: u8 } }
    check_components! {
        #[check_trait(CheckProvider)]
        #[check_providers(Provider)]
        App { GreeterComponent, ShowerComponent: u8 }
    }
    pub fn run(shop: &Shop<u8>, pointer: &Pointer) {
        shop.greet();
        pointer.show(&1u8);
    }
";

/// Check that the walk for an overflow of `requirement`, at the place that `place` finds in
/// [`CALLS`], starts at the requirement `expected`.
fn check(
    place: impl for<'tcx> FnOnce(TyCtxt<'tcx>) -> Span + Send,
    requirement: &str,
    expected: Option<&str>,
) {
    check_in(CALLS, place, requirement, expected);
}

/// What [`check`] does, in `program`.
fn check_in(
    program: &str,
    place: impl for<'tcx> FnOnce(TyCtxt<'tcx>) -> Span + Send,
    requirement: &str,
    expected: Option<&str>,
) {
    with_resolved_tcx(program, |tcx| {
        let caret = place(tcx);
        let found = StartCx { tcx }.explain_overflow(caret, requirement);
        let start = found.map(|explanation| match explanation {
            OverflowExplanation::Endless {
                overflow: WiringOverflow::Growing { larger, .. },
                ..
            } => larger.expect("the walk names its start"),
            other => panic!("the walk gives no {other:?}"),
        });
        assert_eq!(start.as_deref(), expected, "`{requirement}`");
    });
}

/// The place of the entry of the check of `App`.
fn entry(tcx: TyCtxt<'_>) -> Span {
    first_entry(tcx, "__CheckApp")
}

/// The place of the first entry of the check trait `name`.
fn first_entry(tcx: TyCtxt<'_>, name: &str) -> Span {
    let check = tcx.all_impls(trait_named(tcx, name)).next();
    impl_self_ty_span(tcx, check.expect("the entry's impl")).expect("a place")
}

/// The place of the call of the method `name`.
fn call(tcx: TyCtxt<'_>, name: &str) -> Span {
    let found = local_body_exprs(tcx).find_map(|expr| match expr.kind {
        ExprKind::MethodCall(method, ..) if method.ident.as_str() == name => Some(expr.span),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("a call of `{name}`"))
}

// Property: at an entry of a check, the reason is that of the entry's requirement, whatever the
//   message names, also where it names a requirement that the program has.
#[test]
fn an_entry_gives_its_own_requirement() {
    let expected = Some("App: CanGreet");
    check(entry, "Other: CanWave", expected);
    check_in(TABLES, entry, "App: HasItemType", expected);
}

// Property: at an entry that lists a provider, the reason is that of the provider's obligation, in
//   the wiring of the context that the entry checks. The message chooses among the entries.
// Relies on: the postcondition of `provider_entry_obligation`, and its tests.
#[test]
fn an_entry_of_a_provider_gives_the_one_that_the_message_names() {
    for (bound, expected) in [
        (
            "GreeterComponent, App",
            Some("Provider: Greeter<App> in App"),
        ),
        (
            "ShowerComponent, App, u8",
            Some("Provider: Shower<App, u8> in App"),
        ),
        ("ShowerComponent, App, u16", None),
    ] {
        let requirement = format!("Provider: cgp::macro_prelude::IsProviderFor<{bound}>");
        let place = |tcx: TyCtxt<'_>| first_entry(tcx, "CheckProvider");
        check_in(TABLES, place, &requirement, expected);
    }
}

// Property: at a place that is no entry and no call, the reason is that of the requirement that
//   the message names: of a consumer trait, of a `#[cgp_fn]`, or of the trait of an abstract type.
// Relies on: the postcondition of `named_obligation`, and its tests.
#[test]
fn a_message_gives_its_requirement_at_any_place() {
    for (requirement, start) in [
        ("App: CanGreet", "App: CanGreet"),
        ("App: PrintName", "App: PrintName"),
        ("<App as HasItemType>::Item == _", "App: HasItemType"),
    ] {
        let place = |tcx: TyCtxt<'_>| tcx.def_span(trait_named(tcx, "CanShow"));
        check_in(TABLES, place, requirement, Some(start));
    }
}

// Property: a call settles what the message alone does not: an instance of a generic table, and
//   the parameters of a trait, also where the message is on an associated type of the trait. The
//   context is the one of the message, and not the receiver that leads to it. A receiver of another
//   definition than the message names gives nothing.
#[test]
fn a_call_gives_the_context_that_the_message_names() {
    for (method, requirement, start) in [
        ("greet", "Shop<u8>: CanGreet", Some("Shop<u8>: CanGreet")),
        ("show", "App: CanShow<u8>", Some("App: CanShow<u8>")),
        (
            "show",
            "<App as CanShow<u8>>::Shown == _",
            Some("App: CanShow<u8>"),
        ),
        ("greet", "Other<u8>: CanGreet", None),
        ("show", "Other: CanShow<u8>", None),
    ] {
        check_in(TABLES, |tcx| call(tcx, method), requirement, start);
    }
}

// Property: at a call, the reason is that of the trait that the message names, a consumer trait or
//   a blanket trait, with the types that the arguments fix. A walk without a cut gives none.
#[test]
fn a_call_gives_the_trait_that_the_message_names() {
    let expected = Some("App: CanShow<u8>");
    check(|tcx| call(tcx, "show"), "App: CanShow<_>", expected);
    let expected = Some("App: PrintName");
    check(|tcx| call(tcx, "print_name"), "App: PrintName", expected);
    check(|tcx| call(tcx, "wave"), "App: CanWave", None);
}

// Property: of two consumer traits with one name and one method, the reason is that of the one
//   whose path the message has, whichever is defined first, with parameters and without.
#[test]
fn a_call_gives_the_trait_at_the_path_of_the_message() {
    for (method, requirement, start) in [
        ("bow", "App: first::CanBow", "App: first::CanBow"),
        ("bow", "App: second::CanBow", "App: second::CanBow"),
        (
            "point",
            "App: first::CanPoint<_>",
            "App: first::CanPoint<u8>",
        ),
        (
            "point",
            "App: second::CanPoint<u8>",
            "App: second::CanPoint<u8>",
        ),
    ] {
        let expected = Some(start);
        check(|tcx| call(tcx, method), requirement, expected);
    }
}

// Property: where the message names no type with a table, nothing says why for a call of another
//   trait than the message names, or on a context with a type parameter, nor for a place without a
//   call.
#[test]
fn another_place_gives_no_requirement() {
    check(|tcx| call(tcx, "show"), "App: CanGreet", None);
    check(|tcx| call(tcx, "greet"), "Held<T>: CanGreet", None);
    check(
        |tcx| tcx.def_span(trait_named(tcx, "CanShow")),
        "App: CanShow<u8>",
        None,
    );
}

// Property: an endless lookup names a consumer trait exactly when its trait is one by its
//   definition and the message has a bound on it: at a check as the trait prints with the
//   parameters of the entry, and at any other use as the message writes it.
// Concern: a `#[cgp_fn]` can have the name of a consumer trait in another module.
// Handled: the definition of the trait decides, and not its name.
#[test]
fn an_endless_lookup_names_its_consumer_trait() {
    type Place = for<'tcx> fn(TyCtxt<'tcx>) -> Span;
    let anywhere: Place = |tcx| tcx.def_span(trait_named(tcx, "CanShow"));
    let listed: Place = |tcx| first_entry(tcx, "CheckProvider");
    let cases: [(Place, &str, Option<&str>); 9] = [
        (
            entry,
            "App: CanUseComponent<GreeterComponent>",
            Some("CanGreet"),
        ),
        (
            |tcx| first_entry(tcx, "CheckShows"),
            "App: CanUseComponent<ShowerComponent, u8>",
            Some("CanShow<u8>"),
        ),
        (anywhere, "App: CanGreet", Some("CanGreet")),
        (anywhere, "App: other::PrintName", Some("other::PrintName")),
        (
            |tcx| call(tcx, "show"),
            "App: CanShow<_>",
            Some("CanShow<_>"),
        ),
        (anywhere, "App: HasItemType", Some("HasItemType")),
        (anywhere, "<App as HasItemType>::Item == _", None),
        (anywhere, "App: PrintName", None),
        (
            listed,
            "Provider: cgp::macro_prelude::IsProviderFor<GreeterComponent, App>",
            None,
        ),
    ];
    for (place, requirement, expected) in cases {
        with_resolved_tcx(TABLES, |tcx| {
            let found = StartCx { tcx }.explain_overflow(place(tcx), requirement);
            let Some(OverflowExplanation::Endless { consumer, .. }) = found else {
                panic!("`{requirement}` gives {found:?}");
            };
            assert_eq!(consumer.as_deref(), expected, "`{requirement}`");
        });
    }
}
