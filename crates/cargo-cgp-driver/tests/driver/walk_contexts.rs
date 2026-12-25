//! The context that a node is about, and which requirements belong to it.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::walk::{
    is_context_side, is_descendable, is_other_context_provider, is_workaround_plumbing,
    rooted_context,
};
use cargo_cgp_facts::CanResolveProjection as _;
use rustc_middle::ty::{self, Ty};

use crate::driver::subject::with_subject;
use crate::driver::walked::clause;

/// `App` and `Inner` have wiring, as `Vec<u8>` has, and `Plain` has none. `Empty` is the builder of
/// `Inner`.
const SHOP: &str = "\
    use cgp::core::component::{CanUseComponent, DelegateComponent, IsProviderFor};\n\
    use cgp::core::field::traits::HasBuilder;\n\
    #[cgp_component(Greeter)]\n\
    pub trait CanGreet { fn greet(&self); }\n\
    #[cgp_component(Lender)]\n\
    pub trait CanLend<'a, T> { fn lend(&self, value: &'a T); }\n\
    #[cgp_auto_getter]\n\
    pub trait HasName { fn name(&self) -> &str; }\n\
    #[cgp_auto_dispatch]\n\
    pub trait HasArea { fn area(&self) -> f64; }\n\
    #[cgp_impl(new GreetHello)]\n\
    impl Greeter { fn greet(&self) {} }\n\
    pub struct App;\n\
    pub struct Plain;\n\
    #[derive(CgpData)]\n\
    pub struct Inner { pub name: String }\n\
    pub type Empty = <Inner as HasBuilder>::Builder;\n\
    delegate_components! { App { GreeterComponent: GreetHello } }\n\
    delegate_components! { Inner { GreeterComponent: GreetHello } }\n\
    delegate_components! { Vec<u8> { GreeterComponent: GreetHello } }";

// Property: a consumer trait on another type that can be a context, one of the crate or one whose
//   definition has wiring for some instance, is about that type, and so is the provider trait of
//   the type that a partial value builds, for that value. Anything else is about the context above
//   it.
#[test]
fn a_consumer_trait_is_about_its_own_context() {
    let cases = [
        ("App", "CanGreet", "App", "App"),
        ("App", "CanGreet", "Inner", "Inner"),
        ("App", "CanGreet", "Plain", "Plain"),
        ("App", "CanGreet", "Vec<u8>", "Vec<u8>"),
        ("App", "CanGreet", "Vec<u16>", "Vec<u16>"),
        ("App", "CanGreet", "Box<u8>", "App"),
        ("App", "CanGreet", "u8", "App"),
        ("App", "HasName", "Inner", "App"),
        ("App", "Greeter", "Inner, App", "App"),
        ("Empty", "Greeter", "Inner, Empty", "Inner"),
        ("Empty", "Greeter", "GreetHello, Empty", "Empty"),
        ("Empty", "Greeter", "Inner, Inner", "Empty"),
        ("Empty", "HasName", "Inner", "Empty"),
        ("App", "Greeter", "Inner, Empty", "App"),
    ];
    for (above, name, types, about) in cases {
        let subject = format!("Subject = ({above}, ({types},), {about})");
        with_subject(SHOP, &subject, |cx, tuple, _| {
            let parts = tuple.tuple_fields();
            let above = cx.resolve_projection(parts[0]).unwrap_or(parts[0]);
            let about = cx.resolve_projection(parts[2]).unwrap_or(parts[2]);
            let node = clause(cx, name, parts[1].tuple_fields());
            let found = rooted_context(cx.tcx, node, above);
            assert_eq!(found, about, "`{name}` of `{types}` below `{above}`");
        });
    }
}

/// What the walk makes of a requirement: whether it belongs to the context, whether the walk goes
/// into it, and whether it belongs to another context.
type Reading = (bool, bool, bool);

/// Run `check` with `App` and the obligation that the first of `types` implements the trait `name`
/// for the others.
fn with_node(
    name: &str,
    types: &str,
    check: impl for<'a, 'tcx> FnOnce(RustcCx<'a, 'tcx>, Ty<'tcx>, ty::PolyTraitClause<'tcx>) + Send,
) {
    with_subject(
        SHOP,
        &format!("Subject = (App, ({types},))"),
        |cx, tuple, _| {
            let node = clause(cx, name, tuple.tuple_fields()[1].tuple_fields());
            check(cx, tuple.tuple_fields()[0], node);
        },
    );
}

/// The requirements that the walk reads, with what it makes of each.
const READINGS: [(&str, &str, Reading); 10] = [
    ("CanGreet", "App", (true, true, false)),
    ("HasName", "App", (true, true, false)),
    ("CanGreet", "Inner", (false, false, false)),
    ("Greeter", "GreetHello, App", (true, true, false)),
    ("Greeter", "GreetHello, Inner", (true, true, true)),
    ("Lender", "GreetHello, App, u8", (true, true, false)),
    ("DelegateComponent", "Inner, u8", (true, true, false)),
    ("HasBuilder", "Inner", (false, true, false)),
    (
        "__CgpDispatchWalk__HasArea__area",
        "Inner, u8",
        (false, true, false),
    ),
    ("Clone", "Vec<u8>", (false, false, false)),
];

// Property: a requirement on the context, one on any provider, and a look-up in a table belong to
//   the context. The walk also goes into a data operation and a dispatch walk, and into nothing
//   else. A provider for another context is told apart, by the first type after its lifetimes.
#[test]
fn a_requirement_belongs_to_the_context_or_not() {
    for (name, types, expected) in READINGS {
        with_node(name, types, |cx, app, node| {
            let found = (
                is_context_side(cx, node, app),
                is_descendable(cx, node, app),
                is_other_context_provider(cx, node, app),
            );
            assert_eq!(found, expected, "`{name}` of `{types}`");
        });
    }
}

// Property: the two checks of a provider are dropped, and no other requirement is.
#[test]
fn only_the_checks_of_a_provider_are_dropped() {
    let checks = [
        (
            "IsProviderFor",
            "GreetHello, GreeterComponent, App, ()",
            true,
        ),
        ("CanUseComponent", "App, GreeterComponent, ()", true),
    ];
    let others = READINGS.map(|(name, types, _)| (name, types, false));
    for (name, types, dropped) in checks.into_iter().chain(others) {
        with_node(name, types, |cx, _, node| {
            assert_eq!(
                is_workaround_plumbing(cx, node),
                dropped,
                "`{name}` of `{types}`"
            );
        });
    }
}
