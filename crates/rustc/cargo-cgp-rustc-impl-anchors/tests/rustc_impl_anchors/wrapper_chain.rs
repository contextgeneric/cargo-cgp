//! The requirements that the bounds of an impl on another type lead to.

use cargo_cgp_leaf::{ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_impl_anchors::WrapperChain;

use crate::rustc_impl_anchors::support::{hops, starts, with_program};

/// Impls on a box that holds `App`, whose bounds lead to a trait of CGP or away from any.
const CHAINS: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Maker)]
    pub trait CanMake { type Made; fn make(&self) -> Self::Made; }
    pub struct App;
    pub trait CanSend<C> {}
    impl<C> CanSend<C> for Box<C> where C: CanGreet {}
    pub trait CanShip<C> {}
    impl<C> CanShip<C> for Box<C> where <C as CanMake>::Made: Send {}
    pub trait CanLose<C> {}
    impl<C> CanLose<C> for Box<C> where C: Copy {}
    pub trait CanGrow {}
    impl<T> CanGrow for Box<T> where Box<Box<T>>: CanGrow {}
    pub trait SendsApp: CanSend<App> {}
    impl SendsApp for Box<App> {}
    pub trait ShipsApp: CanShip<App> + CanSend<App> {}
    impl ShipsApp for Box<App> {}
    pub trait LosesApp: CanLose<App> + CanGrow {}
    impl LosesApp for Box<App> {}
    pub struct Shop;
    pub trait Opens {}
    impl Opens for Shop where Box<App>: CanSend<App> {}
    pub trait OpensShop: Opens {}
    impl OpensShop for Shop {}
    pub struct Mall;
    delegate_components! { Mall { MakerComponent: Sends } }
    impl Opens for Mall where Box<App>: CanSend<App> {}
    impl OpensShop for Mall {}
    pub struct Sends;
    impl cgp::core::component::IsProviderFor<GreeterComponent, Shop> for Sends
    where Box<App>: CanSend<App> {}
    impl Greeter<Shop> for Sends where Box<App>: CanSend<App> { fn greet(_context: &Shop) {} }
";

// Property: the walk starts at the first trait of CGP on a context that the bounds lead to, through
//   the base of an associated type too, below a step for each impl on the way. The type of the impl
//   is not named as a context. Of several lookups that grow, the first is kept.
#[test]
fn the_bounds_lead_to_the_traits_of_a_context() {
    with_program(CHAINS, |program| {
        let found = program.read::<WrapperChain>(program.place("impl SendsApp for Box<App>"), &[]);
        assert_eq!(starts(&found), ["App: CanGreet"]);
        assert_eq!(hops(&found), ["SendsApp", "CanSend<App>"]);
        let resolved = found.expect("a failure");
        assert_eq!(resolved.class, ResolvedClass::Wrapper(WrapperFailure));
        assert_eq!(resolved.context, "Box<App>");
        assert!(!resolved.subject_is_context);

        let found = program.read::<WrapperChain>(program.place("impl ShipsApp for Box<App>"), &[]);
        assert_eq!(starts(&found), ["App: CanMake", "App: CanGreet"]);
        let growing = found.and_then(|resolved| resolved.growing);
        assert_eq!(growing.as_deref(), Some("App: CanMake"));
    });
}

// Property: an impl on a type of the program whose bounds lead further is read too, and its type is
//   named as a context exactly where it carries wiring. The impl of a provider is not read.
#[test]
fn an_impl_on_a_type_with_wiring_is_named_as_one_on_a_context() {
    with_program(CHAINS, |program| {
        let found = program.read::<WrapperChain>(program.place("impl OpensShop for Shop"), &[]);
        assert_eq!(starts(&found), ["App: CanGreet"]);
        assert_eq!(hops(&found), ["OpensShop", "Opens", "CanSend<App>"]);
        assert!(!found.expect("a failure").subject_is_context);
        let of_wired = program.place("impl OpensShop for Mall");
        let found = program.read::<WrapperChain>(of_wired, &[]);
        assert_eq!(hops(&found), ["OpensShop", "Opens", "CanSend<App>"]);
        assert!(found.expect("a failure").subject_is_context);
        let of_provider = program.place("impl Greeter<Shop> for Sends");
        assert_eq!(program.read::<WrapperChain>(of_provider, &[]), None);
    });
}

// Property: bounds that reach no trait of CGP on a context give nothing, also when they never end.
#[test]
fn bounds_that_lead_elsewhere_give_nothing() {
    with_program(CHAINS, |program| {
        let caret = program.place("impl LosesApp for Box<App>");
        assert_eq!(program.read::<WrapperChain>(caret, &[]), None);
    });
}
