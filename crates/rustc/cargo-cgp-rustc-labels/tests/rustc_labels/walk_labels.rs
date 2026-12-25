//! The hop that a requirement reads as, and the requirements without one.

use cargo_cgp_cause::{DepNode, Subject};
use cargo_cgp_facts::CanResolveProjection as _;
use cargo_cgp_rustc_labels::trait_generics;
use cargo_cgp_walk::{CanLabelObligation as _, CanRenderTrait as _};
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_labels::support::{clause, obligation, trait_named, unknown, with_subject};

/// `App` has wiring, and `Plain` has none. `GreetHello` provides `Greeter`, and `CanLend` takes a
/// lifetime.
const SHOP: &str = "\
    use cgp::core::component::{CanUseComponent, DelegateComponent, IsProviderFor, RedirectLookup};\n\
    use cgp::core::field::traits::HasBuilder;\n\
    #[cgp_component(Greeter)]\n\
    pub trait CanGreet { fn greet(&self); }\n\
    #[cgp_component(Lender)]\n\
    pub trait CanLend<'a, T> { fn lend(&self, value: &'a T); }\n\
    #[cgp_auto_dispatch]\n\
    pub trait HasArea { fn area(&self) -> f64; }\n\
    cgp_namespace! { new Routes { GreeterComponent => @shop.GreeterComponent } }\n\
    pub trait IsFilled<const N: usize> {}\n\
    impl IsFilled<3> for Plain {}\n\
    #[cgp_impl(new GreetHello)]\n\
    impl Greeter { fn greet(&self) {} }\n\
    #[cgp_impl(new LendAny)]\n\
    impl<'a, T> Lender<'a, T> { fn lend(&self, _value: &'a T) {} }\n\
    #[derive(CgpData)]\n\
    pub struct App { pub name: String }\n\
    pub struct Plain;\n\
    pub type Empty = <App as HasBuilder>::Builder;\n\
    pub type Short = Path!(@GreeterComponent);\n\
    delegate_components! { App { GreeterComponent: GreetHello } }";

/// The hop of the obligation that the first of `types` implements the trait `name` for the others,
/// below `App`.
fn hop_of(name: &str, types: &str) -> Option<DepNode> {
    let mut hop = None;
    with_subject(
        SHOP,
        &format!("Subject = (App, ({types},))"),
        |cx, tuple, _| {
            let app = tuple.tuple_fields()[0];
            let node = clause(cx, name, tuple.tuple_fields()[1].tuple_fields());
            hop = with_forced_trimmed_paths!(cx.label_obligation(node, app));
        },
    );
    hop
}

// Property: what CGP's own machinery requires has no hop: a check, a copy of a provider's bounds,
//   a look-up in a table or a namespace, the next field of a data operation, a dispatch walk, and
//   the context's own provider trait, which leads on to the provider of its entry.
#[test]
fn a_requirement_of_the_machinery_has_no_hop() {
    let cases = [
        ("CanUseComponent", "App, GreeterComponent, ()"),
        ("CanUseComponent", "Plain, GreeterComponent, ()"),
        ("IsProviderFor", "GreetHello, GreeterComponent, App, ()"),
        ("DelegateComponent", "App, GreeterComponent"),
        ("Routes", "GreeterComponent, App"),
        ("ToFields", "Product![u8]"),
        ("ToFields", "Product![]"),
        ("ToFields", "Sum![u8]"),
        ("ToFields", "Sum![]"),
        ("__CgpDispatchWalk__HasArea__area", "Plain, u8"),
        ("Greeter", "App, App"),
    ];
    for (name, types) in cases {
        assert_eq!(hop_of(name, types), None, "`{name}` of `{types}`");
    }
}

// Property: any other requirement reads as what it asks for: a consumer trait on the context, a
//   provider for its context, or a trait on another type, each with the arguments that the program
//   gives it.
#[test]
fn a_requirement_reads_as_what_it_asks_for() {
    let greet = "provider trait impl `Greeter` with context";
    let cases = [
        (
            "CanGreet",
            "App",
            "[CGP-E101] consumer trait impl `CanGreet` for context `App`",
        ),
        (
            "CanGreet",
            "Plain",
            "[CGP-E104] trait impl `CanGreet` for `Plain`",
        ),
        (
            "CanLend",
            "App, u8",
            "[CGP-E101] consumer trait impl `CanLend<'_, u8>` for context `App`",
        ),
        (
            "Greeter",
            "GreetHello, App",
            &format!("[CGP-E102] {greet} `App` for provider `GreetHello`"),
        ),
        (
            "Greeter",
            "GreetHello, Plain",
            &format!("[CGP-E102] {greet} `Plain` for provider `GreetHello`"),
        ),
        (
            "Lender",
            "LendAny, App, u8",
            "[CGP-E102] provider trait impl `Lender<'_, u8>` with context `App` for provider `LendAny`",
        ),
        (
            "ToFields",
            "App",
            "[CGP-E104] trait impl `ToFields` for `App`",
        ),
        (
            "Clone",
            "Vec<u8>",
            "[CGP-E104] trait impl `Clone` for `Vec<u8>`",
        ),
    ];
    for (name, types, label) in cases {
        let hop = hop_of(name, types).expect("a hop");
        assert_eq!(hop.render(), label, "`{name}` of `{types}`");
    }
}

// Property: a look-up along a path reads as its path and its table, and keeps the arguments that it
//   looks up, which its label leaves out.
#[test]
fn a_look_up_along_a_path_keeps_what_it_looks_up() {
    let looked_up = |types| {
        hop_of(
            "Lender",
            &format!("RedirectLookup<Plain, Short>, App, {types}"),
        )
    };
    let expected = |key: &str| DepNode::Redirect {
        path: "PathCons<GreeterComponent, Nil>".to_owned(),
        table: "Plain".to_owned(),
        key: key.to_owned(),
    };
    assert_eq!(looked_up("u8"), Some(expected("<'_, u8>")));
    assert_eq!(looked_up("u16"), Some(expected("<'_, u16>")));
}

// Property: a consumer trait is on a context only where its type has wiring. A builder is named in
//   words, and as no context.
#[test]
fn only_a_type_with_wiring_is_named_as_a_context() {
    let wired = "[CGP-E101] consumer trait impl `CanGreet` for context `App`";
    let plain = "[CGP-E101] consumer trait impl `CanGreet` for `Plain`";
    let cases = [("App", wired), ("Plain", plain)];
    for (ty, label) in cases {
        with_subject(SHOP, &format!("Subject = ({ty},)"), |cx, tuple, _| {
            let types = tuple.tuple_fields();
            let node = clause(cx, "CanGreet", types);
            let hop = with_forced_trimmed_paths!(cx.label_obligation(node, types[0]));
            assert_eq!(hop.expect("a hop").render(), label);
        });
    }
    with_subject(SHOP, "Subject = Empty", |cx, builder, _| {
        let builder = cx.resolve_projection(builder).expect("a builder");
        let node = clause(cx, "CanGreet", &[builder]);
        let hop = cx.label_obligation(node, builder).expect("a hop");
        let DepNode::Consumer {
            subject,
            is_context,
            ..
        } = hop
        else {
            panic!("a consumer trait on the context: {hop:?}");
        };
        assert!(matches!(subject, Subject::Partial(_)) && !is_context);
    });
}

// Property: a const argument is written as its value.
#[test]
fn a_const_argument_is_written_as_its_value() {
    with_subject(SHOP, "Subject = App", |cx, _, _| {
        let filled = cx.tcx.all_impls(trait_named(cx.tcx, "IsFilled")).next();
        let filled = cx.tcx.impl_trait_ref(filled.expect("an impl"));
        let filled = filled.instantiate_identity().skip_norm_wip();
        assert_eq!(trait_generics(cx.tcx, filled, 1), "<3>");
    });
}

// Property: a provider that the call leaves open has no hop, since it would name none.
#[test]
fn an_open_provider_has_no_hop() {
    with_subject(SHOP, "Subject = (App,)", |cx, tuple, _| {
        let app = tuple.tuple_fields()[0];
        let node = clause(cx, "Greeter", &[unknown(cx.tcx), app]);
        assert_eq!(cx.label_obligation(node, app), None);
    });
}

// Property: a trait reads as its name with the arguments after the skipped types. A lifetime is not
//   skipped, wherever the types start, and a list of types reads as its macro.
#[test]
fn a_trait_reads_with_the_arguments_that_are_not_skipped() {
    let items = "pub trait CanLend<'a, C, T> {}\npub trait CanGreet {}\npub struct App;";
    let subject = "Subject = (App, App, Product![u8])";
    with_subject(items, subject, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        for (name, count, skip, expected) in [
            ("CanLend", 3, 0, "CanLend<App, '_, App, Product![u8]>"),
            ("CanLend", 3, 1, "CanLend<'_, App, Product![u8]>"),
            ("CanLend", 3, 2, "CanLend<'_, Product![u8]>"),
            ("CanLend", 3, 3, "CanLend<'_>"),
            ("CanGreet", 1, 1, "CanGreet"),
            ("CanGreet", 1, 2, "CanGreet"),
        ] {
            let bound = obligation(cx, name, &types[..count]);
            let found = with_forced_trimmed_paths!(cx.render_trait(bound, skip));
            assert_eq!(found, expected, "`{name}` after {skip} types");
        }
    });
}
