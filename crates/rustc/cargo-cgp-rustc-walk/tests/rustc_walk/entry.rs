//! What a walk's result is headed by, and the requirements from which no walk starts.

use cargo_cgp_cause::{ChainNode, DepNode};
use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, Leaf, ProviderFailure, RealLeaf,
    Resolved, ResolvedClass, WrapperFailure,
};
use cargo_cgp_rustc_testing::{bound_on, with_subject};
use cargo_cgp_rustc_walk::{
    ResolveLeaves as _, ResolveProviderLeaves as _, WalkOverflow as _, class_for,
};
use cargo_cgp_wiring_overflow::{OverflowReason, WiringOverflow};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};

use crate::rustc_walk::walk_cx::WalkCx;

/// Each context shows a type by a provider that needs the trait `Plain`, which none has. A `Loop`
/// is shown by showing it again.
const SHOP: &str = "
    pub trait Plain {}
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_impl(new ShowPlain)]
    #[uses(Plain)]
    impl<T> Shower<T> { fn show(&self, _value: &T) {} }
    pub struct Loop;
    #[cgp_impl(new ShowLoop)]
    #[uses(CanShow<Loop>)]
    impl Shower<Loop> { fn show(&self, _value: &Loop) {} }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    pub struct App;
    pub struct Lent<'a>(pub &'a u8);
    pub struct Held<T>(pub T);
    delegate_components! {
        App {
            open ShowerComponent;
            @ShowerComponent.u8: ShowPlain,
            @ShowerComponent.Loop: ShowLoop,
        }
    }
    delegate_components! { <'a> Lent<'a> { ShowerComponent: ShowPlain } }
    delegate_components! { <T> Held<T> { ShowerComponent: ShowPlain } }
    pub struct Rented<'a>(pub &'a u8);
    delegate_components! { <'a> Rented<'a> { ShowerComponent: ShowLoop } }
";

/// The requirement that the first of `types` implements the trait `name` for the others.
fn clause<'tcx>(tcx: TyCtxt<'tcx>, name: &str, types: &[Ty<'tcx>]) -> ty::PolyTraitClause<'tcx> {
    ty::Binder::dummy(bound_on(tcx, name, types.iter().copied())).upcast(tcx)
}

/// The words of the one cause of `resolved`, and the first step that leads to it.
fn cause(resolved: &Resolved) -> (String, DepNode) {
    let [cause] = &resolved.causes[..] else {
        panic!("one cause");
    };
    let Leaf::Bound(bound) = &cause.leaf else {
        panic!("a bound");
    };
    let ChainNode::<RealLeaf>::Hop(first) = &cause.paths[0][0] else {
        panic!("a step");
    };
    (bound.summary.clone(), first.clone())
}

// Property: a walk from a consumer trait is headed by the trait with its arguments, on its context.
//   A lifetime in the context makes no difference to the first step.
#[test]
fn a_walk_is_headed_by_the_trait_that_it_starts_at() {
    with_subject(
        SHOP,
        "Subject = (App, Lent<'static>, u8)",
        |tcx, types, _| {
            let types = types.tuple_fields();
            for (context, name) in [(types[0], "App"), (types[1], "Lent<'_>")] {
                let top = clause(tcx, "CanShow", &[context, types[2]]);
                let cx = WalkCx { tcx };
                let found = with_forced_trimmed_paths!(cx.resolve_leaves(top)).expect("a failure");
                assert_eq!(found.context, name);
                assert_eq!(found.consumers, ["CanShow<u8>"]);
                assert_eq!(found.class, ResolvedClass::Consumer(ConsumerFailure));
                assert!(found.subject_is_context);
                let (words, first) = cause(&found);
                assert_eq!(words, format!("<{name} as Plain>"));
                assert!(matches!(first, DepNode::Consumer { .. }), "{first:?}");
            }
        },
    );
}

// Property: a walk from a provider is headed by the provider and by its trait without the context.
#[test]
fn a_walk_from_a_provider_is_headed_by_the_provider() {
    with_subject(SHOP, "Subject = (App, ShowPlain, u8)", |tcx, types, _| {
        let [app, provider, byte] = types.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let top = clause(tcx, "Shower", &[provider, app, byte]);
        let cx = WalkCx { tcx };
        let found = with_forced_trimmed_paths!(cx.resolve_provider_leaves(top, app));
        let found = found.expect("a failure");
        assert_eq!(found.context, "App");
        assert_eq!(found.consumers, ["Shower<u8>"]);
        let provider = "ShowPlain".to_owned();
        assert_eq!(
            found.class,
            ResolvedClass::Provider(ProviderFailure { provider })
        );
        assert_eq!(cause(&found).0, "<App as Plain>");
    });
}

// Property: no walk starts at a requirement that holds a type parameter, though its wiring would
//   lead to a cause.
#[test]
fn no_walk_starts_at_a_type_parameter() {
    let subject = "Subject<T> = (Held<T>, ShowPlain, u8)";
    with_subject(SHOP, subject, |tcx, types, _| {
        let [held, provider, byte] = types.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let cx = WalkCx { tcx };
        let consumer = clause(tcx, "CanShow", &[held, byte]);
        assert_eq!(cx.resolve_leaves(consumer), None);
        assert_eq!(cx.walk_overflow(consumer, held), None);
        let of_provider = clause(tcx, "Shower", &[provider, held, byte]);
        assert_eq!(cx.resolve_provider_leaves(of_provider, held), None);
    });
}

// Property: a walk that meets its requirement again says so, and finds no cause. One that ends at
//   its causes has no such reason.
#[test]
fn a_walk_that_never_ends_says_why() {
    with_subject(SHOP, "Subject = (App, Loop, u8)", |tcx, types, _| {
        let [app, looped, byte] = types.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let cx = WalkCx { tcx };
        with_forced_trimmed_paths!({
            let endless = clause(tcx, "CanShow", &[app, looped]);
            let reason = cx.walk_overflow(endless, app);
            assert!(
                matches!(
                    reason,
                    Some(OverflowReason::NeverResolves(WiringOverflow::Cycle { .. }))
                ),
                "{reason:?}"
            );
            assert_eq!(cx.resolve_leaves(endless), None);
            assert_eq!(
                cx.walk_overflow(clause(tcx, "CanShow", &[app, byte]), app),
                None
            );
        });
    });
}

// Property: a walk says why also for a requirement that holds a lifetime parameter.
// Concern: the compiler counts a lifetime parameter as a parameter, and no walk starts at a type
//   parameter.
// Handled: the lifetimes are erased before the question.
#[test]
fn a_lifetime_parameter_does_not_stop_the_walk() {
    with_subject(SHOP, "Subject<'a> = (Rented<'a>, Loop)", |tcx, types, _| {
        let [rented, looped] = types.tuple_fields()[..] else {
            panic!("the alias has two types");
        };
        let cx = WalkCx { tcx };
        let reason = with_forced_trimmed_paths!(
            cx.walk_overflow(clause(tcx, "CanShow", &[rented, looped]), rented)
        );
        assert!(
            matches!(
                reason,
                Some(OverflowReason::NeverResolves(WiringOverflow::Cycle { .. }))
            ),
            "{reason:?}"
        );
    });
}

// Property: a builder step is one by its trait, and is headed by the partial value that it runs on.
#[test]
fn a_builder_step_is_headed_by_its_partial_value() {
    let items = "
        #[derive(CgpData)]
        pub struct Person { pub age: u8 }
        #[cgp_fn]
        #[builder(age => build_age)]
        pub fn make_age() -> u8 { 1 }
    ";
    let subject = "Subject = __PartialPerson<cgp::core::field::impls::IsNothing>";
    with_subject(items, subject, |tcx, partial, _| {
        let found = with_forced_trimmed_paths!(class_for(tcx, clause(tcx, "BuildAge", &[partial])));
        let ResolvedClass::BuilderStep(BuilderStepFailure { value: Some(value) }) = found.class
        else {
            panic!("a builder step on a partial value: {found:?}");
        };
        assert_eq!(value.target, "Person");
    });
}

// Property: a consumer trait is one on any type, whose type is then a context. The type of another
//   trait is a context only with wiring of its own.
#[test]
fn a_trait_and_its_type_decide_the_class() {
    let consumer = ResolvedClass::Consumer(ConsumerFailure);
    let wrapper = ResolvedClass::Wrapper(WrapperFailure);
    let operation = ResolvedClass::DataOperation(DataOperationFailure);
    with_subject(SHOP, "Subject = (App, Loop, u8)", |tcx, types, _| {
        let [app, unwired, byte] = types.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        for (name, types, class, subject_is_context) in [
            ("CanShow", &[app, byte][..], &consumer, true),
            ("CanShow", &[unwired, byte], &consumer, true),
            ("PrintName", &[app], &wrapper, true),
            ("PrintName", &[unwired], &wrapper, false),
            ("Plain", &[unwired], &wrapper, false),
            ("HasBuilder", &[app], &operation, true),
            ("HasBuilder", &[unwired], &operation, false),
        ] {
            let found = class_for(tcx, clause(tcx, name, types));
            assert_eq!(&found.class, class, "`{name}` of {}", types[0]);
            assert_eq!(
                found.subject_is_context, subject_is_context,
                "`{name}` of {}",
                types[0]
            );
        }
    });
}
