//! The context that a node is about, and which requirements belong to it.

use cargo_cgp_driver::resolve::walk::{
    is_context_side, is_descendable, is_other_context_provider, is_workaround_plumbing,
    rooted_context,
};
use cargo_cgp_facts::CanResolveProjection as _;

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
/// into it, whether it belongs to another context, and whether it is dropped.
type Reading = (bool, bool, bool, bool);

// Property: a requirement on the context, one on any provider, and a look-up in a table belong to
//   the context. The walk also goes into a data operation and a dispatch walk, and into nothing
//   else. A provider for another context is told apart, by the first type after its lifetimes. The
//   two checks of a provider are dropped, and no other requirement is.
#[test]
fn a_requirement_belongs_to_the_context_or_not() {
    let cases: [(&str, &str, Reading); 11] = [
        ("CanGreet", "App", (true, true, false, false)),
        ("HasName", "App", (true, true, false, false)),
        ("CanGreet", "Inner", (false, false, false, false)),
        ("Greeter", "GreetHello, App", (true, true, false, false)),
        ("Greeter", "GreetHello, Inner", (true, true, true, false)),
        ("Lender", "GreetHello, App, u8", (true, true, false, false)),
        ("DelegateComponent", "Inner, u8", (true, true, false, false)),
        ("HasBuilder", "Inner", (false, true, false, false)),
        (
            "__CgpDispatchWalk__HasArea__area",
            "Inner, u8",
            (false, true, false, false),
        ),
        ("Clone", "Vec<u8>", (false, false, false, false)),
        (
            "IsProviderFor",
            "GreetHello, GreeterComponent, App, ()",
            (false, false, false, true),
        ),
    ];
    for (name, types, expected) in cases {
        let subject = format!("Subject = (App, ({types},))");
        with_subject(SHOP, &subject, |cx, tuple, _| {
            let app = tuple.tuple_fields()[0];
            let node = clause(cx, name, tuple.tuple_fields()[1].tuple_fields());
            let found = (
                is_context_side(cx.tcx, node, app),
                is_descendable(cx.tcx, node, app),
                is_other_context_provider(cx.tcx, node, app),
                is_workaround_plumbing(cx.tcx, node),
            );
            assert_eq!(found, expected, "`{name}` of `{types}`");
        });
    }
}
