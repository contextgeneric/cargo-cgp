//! From which requirement the reason of an overflow is looked for.

use cargo_cgp_cause::LeafTypeProviderComponent;
use cargo_cgp_claim::Claim;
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
use cargo_cgp_wiring_overflow::WiringOverflow;
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_hir::ExprKind;
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{PolyTraitClause, TyCtxt};
use rustc_span::Span;

/// A context whose walk names the requirement from which it starts as one that grows. A walk from
/// `CanWave` ends without a cut.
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
fn growing(start: &str) -> WiringOverflow {
    WiringOverflow::Growing {
        larger: Some(start.to_owned()),
        growing: None,
    }
}

impl<'tcx> WalkOverflow<'tcx> for StartCx<'tcx> {
    fn walk_overflow(&self, top: PolyTraitClause<'tcx>) -> Option<WiringOverflow> {
        let start = with_no_trimmed_paths!(top.to_string());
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

/// Check the reason that is found at the place that `place` finds, for an overflow of
/// `requirement`.
fn check(
    place: impl for<'tcx> FnOnce(TyCtxt<'tcx>) -> Span + Send,
    requirement: &str,
    expected: Option<Claim<WiringOverflow>>,
) {
    with_resolved_tcx(CALLS, |tcx| {
        let caret = place(tcx);
        let found = StartCx { tcx }.explain_overflow(caret, requirement);
        assert_eq!(found, expected, "`{requirement}`");
    });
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
//   message names.
#[test]
fn an_entry_gives_its_own_requirement() {
    let entry = |tcx: TyCtxt<'_>| {
        let check = tcx.all_impls(trait_named(tcx, "__CheckApp")).next();
        impl_self_ty_span(tcx, check.expect("the entry's impl")).expect("a place")
    };
    let expected = Some(Claim::Take(growing("App: CanGreet")));
    check(entry, "Other: CanWave", expected);
}

// Property: at a call, the reason is that of the consumer trait that the message names, with the
//   types that the arguments fix. A walk without a cut drops the overflow.
#[test]
fn a_call_gives_the_trait_that_the_message_names() {
    let expected = Some(Claim::Take(growing("App: CanShow<u8>")));
    check(|tcx| call(tcx, "show"), "App: CanShow<_>", expected);
    check(|tcx| call(tcx, "wave"), "App: CanWave", Some(Claim::Drop));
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
        let expected = Some(Claim::Take(growing(start)));
        check(|tcx| call(tcx, method), requirement, expected);
    }
}

// Property: nothing says why for a call of another trait than the message names, of a trait that is
//   no consumer trait, or on a context with a type parameter, nor for a place without a call.
#[test]
fn another_place_gives_no_requirement() {
    check(|tcx| call(tcx, "show"), "App: CanGreet", None);
    check(|tcx| call(tcx, "print_name"), "App: PrintName", None);
    check(|tcx| call(tcx, "greet"), "Held<T>: CanGreet", None);
    check(
        |tcx| tcx.def_span(trait_named(tcx, "CanShow")),
        "App: CanShow<u8>",
        None,
    );
}
