//! The hop that a requirement reads as, and the requirements without one.

use cargo_cgp_cause::{DepNode, Subject};
use cargo_cgp_driver::resolve::label::{label_for, trait_generics};
use cargo_cgp_facts::CanResolveProjection as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::subject::{trait_named, with_subject};
use crate::driver::walked::{clause, hop_words, unknown};

/// `App` has wiring, and `Plain` has none. `GreetHello` provides `Greeter`, and `CanLend` takes a
/// lifetime.
const SHOP: &str = "\
    use cgp::core::component::{CanUseComponent, DelegateComponent, IsProviderFor, RedirectLookup};\n\
    use cgp::core::field::traits::HasBuilder;\n\
    #[cgp_component(Greeter)]\n\
    pub trait CanGreet { fn greet(&self); }\n\
    #[cgp_component(Lender)]\n\
    pub trait CanLend<'a, T> { fn lend(&self, value: &'a T); }\n\
    #[cgp_component(Encoder)]\n\
    #[derive_dispatch]\n\
    pub trait CanEncode<T> { fn encode(&self, #[dispatch] value: &T); }\n\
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
    pub type Route = Path!(@shop.GreeterComponent);\n\
    delegate_components! { App { GreeterComponent: GreetHello } }";

/// Check the hop of the obligation that the first of `types` implements the trait `name` for the
/// others, below the context `context`.
fn check_hop(context: &str, name: &str, types: &str, expected: Option<&str>) {
    let subject = format!("Subject = ({context}, ({types},))");
    with_subject(SHOP, &subject, |cx, tuple, _| {
        let types = tuple.tuple_fields()[1].tuple_fields();
        let hop = with_forced_trimmed_paths!(label_for(
            cx.tcx,
            clause(cx, name, types),
            tuple.tuple_fields()[0]
        ));
        let words = hop.as_ref().map(hop_words);
        assert_eq!(words.as_deref(), expected, "`{name}` of `{types}`");
    });
}

// Property: what CGP's own machinery requires has no hop: a check, a copy of a provider's bounds,
//   a look-up in a table or a namespace, the next field of a data operation, a dispatch walk, and
//   the context's own provider trait, which leads on to the provider of its entry.
#[test]
fn a_requirement_of_the_machinery_has_no_hop() {
    let cases = [
        ("CanUseComponent", "App, GreeterComponent, ()"),
        ("IsProviderFor", "GreetHello, GreeterComponent, App, ()"),
        ("DelegateComponent", "App, GreeterComponent"),
        ("Routes", "GreeterComponent, App"),
        ("ToFields", "Product![u8]"),
        ("ToFields", "Product![]"),
        ("ToFields", "Sum![u8]"),
        ("ToFields", "Sum![]"),
        ("Greeter", "App, App"),
    ];
    for (name, types) in cases {
        check_hop("App", name, types, None);
    }
}

// Property: any other requirement reads as what it asks for: a consumer trait on the context, a
//   provider for its context, a look-up along a path, or a trait on another type.
#[test]
fn a_requirement_reads_as_what_it_asks_for() {
    let route = "RedirectLookup<App, Route>, App";
    let cases = [
        ("App", "CanGreet", "App", "CanGreet for `App`"),
        ("App", "CanGreet", "Plain", "CanGreet of `Plain`"),
        ("App", "CanLend", "App, u8", "CanLend<'_, u8> for `App`"),
        ("App", "Greeter", "GreetHello, App", "GreetHello"),
        ("App", "Greeter", "GreetHello, Plain", "GreetHello"),
        ("App", "Lender", "LendAny, App, u8", "LendAny"),
        ("App", "ToFields", "App", "ToFields of `App`"),
        ("App", "Clone", "Vec<u8>", "Clone of `Vec<u8>`"),
    ];
    for (context, name, types, words) in cases {
        check_hop(context, name, types, Some(words));
    }
    with_subject(SHOP, &format!("Subject = ({route})"), |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let hop = label_for(cx.tcx, clause(cx, "Greeter", types), types[1]).expect("a hop");
        assert!(hop.render().contains("redirect lookup"), "{hop:?}");
    });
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
            let hop = with_forced_trimmed_paths!(label_for(cx.tcx, node, types[0]));
            assert_eq!(hop.expect("a hop").render(), label);
        });
    }
    with_subject(SHOP, "Subject = Empty", |cx, builder, _| {
        let builder = cx.resolve_projection(builder).expect("a builder");
        let node = clause(cx, "CanGreet", &[builder]);
        let hop = label_for(cx.tcx, node, builder).expect("a hop");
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
        assert_eq!(label_for(cx.tcx, node, app), None);
    });
}
