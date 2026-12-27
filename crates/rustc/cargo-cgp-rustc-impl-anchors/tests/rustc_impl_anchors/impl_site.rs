//! The requirements behind an impl on a context, and behind a bound of an impl's own.

use cargo_cgp_leaf::{ResolvedClass, WrapperFailure};
use cargo_cgp_rustc_impl_anchors::ImplSite;

use crate::rustc_impl_anchors::support::{hops, starts, with_program};

/// `App` lacks what the traits above `CanRun` need. `Plain` is an ordinary trait that it lacks too.
const IMPLS: &str = "
    use cgp::core::component::DelegateComponent;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_fn]
    pub fn print_name(&self, #[implicit] name: &str) { let _ = name; }
    pub trait Plain {}
    pub trait CanRun: CanGreet + Plain + PrintName { fn run(&self); fn stop(&self); }
    #[derive(HasField)]
    pub struct App {}
    pub struct Safe;
    pub fn only_plain<T: Plain>(_value: T) {}
    impl CanRun for App {
        fn run(&self) { self.greet() }
        fn stop(&self) { only_plain(1u8) }
    }
    impl Plain for Safe where App: CanGreet, u8: Plain {}
    #[cgp_impl(new Greets)]
    impl Greeter { fn greet(&self) {} }
    impl CanGreet for Box<App> { fn greet(&self) {} }
    pub struct Mall;
    delegate_components! { Mall { GreeterComponent: GreetNamed } }
    #[cgp_impl(new GreetNamed)]
    impl<Shop: Plain> Greeter for Shop { fn greet(&self) {} }
    pub trait CanOpen: CanGreet {}
    impl CanOpen for Mall {}
    #[cgp_component(Closer)]
    pub trait CanClose: CanGreet { fn close(&self); }
    impl CanClose for App { fn close(&self) {} }
    pub struct SpareKey;
    pub struct OtherKey;
    pub struct Bundle;
    impl DelegateComponent<OtherKey> for Bundle { type Delegate = Greets; }
    impl DelegateComponent<GreeterComponent> for Bundle
    where
        Bundle: DelegateComponent<SpareKey>,
        Bundle : DelegateComponent<OtherKey>,
        Mall: DelegateComponent<GreeterComponent>,
        App: DelegateComponent<GreeterComponent>,
    {
        type Delegate = Greets;
    }
    impl Plain for Bundle where App: DelegateComponent<SpareKey> {}
";

// Property: an impl on a context stands for each trait of CGP above its own that does not hold, and
//   for no ordinary one. The chain starts at the impl's trait. A call that forwards to such a trait
//   counts as the impl, and other code in a body does not. Of several lookups that grow, the first
//   is kept.
#[test]
fn an_impl_stands_for_the_traits_above_its_own() {
    with_program(IMPLS, |program| {
        for text in ["impl CanRun for App", "self.greet()"] {
            let found = program.read::<ImplSite>(program.place(text), &[]);
            assert_eq!(
                starts(&found),
                ["App: CanGreet", "App: PrintName"],
                "`{text}`"
            );
            assert_eq!(hops(&found), ["CanRun"], "`{text}`");
            let resolved = found.expect("a failure");
            assert_eq!(resolved.growing.as_deref(), Some("App: CanGreet"));
            assert_eq!(resolved.class, ResolvedClass::Wrapper(WrapperFailure));
            assert_eq!(
                (&resolved.context[..], &resolved.consumers[..]),
                ("App", &["CanRun".to_owned()][..])
            );
            assert!(!resolved.subject_is_context, "`App` wires nothing");
        }
        let inside = program.place("only_plain(1u8)");
        assert_eq!(program.read::<ImplSite>(inside, &[]), None);
    });
}

// Property: the type of the impl is named as a context where it carries wiring, and where the trait
//   of the impl is a consumer trait.
#[test]
fn a_type_with_wiring_or_of_a_consumer_trait_is_a_context() {
    with_program(IMPLS, |program| {
        for text in ["impl CanOpen for Mall", "impl CanClose for App"] {
            let found = program.read::<ImplSite>(program.place(text), &[]);
            assert!(found.expect("a failure").subject_is_context, "`{text}`");
        }
    });
}

// Property: a bound of the impl's own that requires a consumer trait of a context, at the caret,
//   stands for itself, whatever the impl is on. An ordinary bound does not.
#[test]
fn a_bound_of_an_impl_stands_for_itself() {
    with_program(IMPLS, |program| {
        let found = program.read::<ImplSite>(program.place("App: CanGreet"), &[]);
        assert_eq!(starts(&found), ["App: CanGreet"]);
        assert_eq!(hops(&found), Vec::<String>::new());
        let ordinary = program.place("u8: Plain");
        assert_eq!(program.read::<ImplSite>(ordinary, &[]), None);
    });
}

// Property: a bound that looks up an entry in the table of a context, at the caret, stands for
//   itself when the table lacks the entry. One that the table has gives nothing.
// Concern: the entry of `Key -> Table` requires its own key of the other table, and has an anchor
//   of its own, which names the component that the entry wires.
// Handled: a bound for the key of the entry itself gives nothing.
#[test]
fn a_bound_on_an_entry_of_a_table_stands_for_itself() {
    with_program(IMPLS, |program| {
        for (text, expected) in [
            (
                "Bundle: DelegateComponent<SpareKey>",
                &["Bundle: DelegateComponent<SpareKey>"][..],
            ),
            (
                "App: DelegateComponent<SpareKey>",
                &["App: DelegateComponent<SpareKey>"],
            ),
            ("Bundle : DelegateComponent<OtherKey>", &[]),
            ("Mall: DelegateComponent<GreeterComponent>", &[]),
            ("App: DelegateComponent<GreeterComponent>", &[]),
        ] {
            let found = program.read::<ImplSite>(program.place(text), &[]);
            assert_eq!(starts(&found), expected, "`{text}`");
            if let Some(resolved) = found {
                assert_eq!(resolved.class, ResolvedClass::Wrapper(WrapperFailure));
            }
        }
    });
}

// Property: the impl of a provider is not read, and neither is one on a type that is no context.
#[test]
fn an_impl_of_a_provider_or_on_another_type_is_not_read() {
    with_program(IMPLS, |program| {
        for text in ["impl Greeter {", "impl CanGreet for Box<App>"] {
            let found = program.read::<ImplSite>(program.place(text), &[]);
            assert_eq!(found, None, "`{text}`");
        }
    });
}
