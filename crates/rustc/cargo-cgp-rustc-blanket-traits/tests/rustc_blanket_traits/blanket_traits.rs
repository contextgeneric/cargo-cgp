//! The recognizing of a blanket trait, over the traits of a program and of CGP.

use cargo_cgp_rustc_blanket_traits::is_blanket_trait;
use cargo_cgp_rustc_testing::{trait_named, with_subject};

// Property: a blanket trait is one with an impl for a type parameter whose bounds lead to CGP, by
//   one of its crates, by a consumer trait, or by another blanket trait within four steps. Both
//   traits of a component count, and a trait of CGP's crates does not.
#[test]
fn a_blanket_trait_is_known_by_its_bounds() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); }
        #[cgp_fn] pub fn step_one(&self, #[implicit] name: &str) -> usize { name.len() }
        #[cgp_fn] #[uses(CanGreet)] pub fn by_consumer(&self) { self.greet(); }
        #[cgp_fn] #[uses(StepOne)] pub fn step_two(&self) {}
        #[cgp_fn] #[uses(StepTwo)] pub fn step_three(&self) {}
        #[cgp_fn] #[uses(StepThree)] pub fn step_four(&self) {}
        #[cgp_fn] #[uses(StepFour)] pub fn step_five(&self) {}
        #[cgp_fn] pub fn needs_nothing(&self) {}
        pub trait Plain {}
        impl<T: Clone> Plain for T {}
        pub trait ForOne {}
        impl ForOne for u8 {}
        pub struct Shop;
        impl CanGreet for Shop { fn greet(&self) {} }
        pub trait ForOutput {}
        impl ForOutput for <u8 as std::ops::Add>::Output where Shop: CanGreet {}";
    with_subject(items, "Subject = u8", |tcx, _, _| {
        for (name, expected) in [
            ("StepOne", true),
            ("ByConsumer", true),
            ("StepTwo", true),
            ("StepFour", true),
            ("StepFive", false),
            ("NeedsNothing", false),
            ("Plain", false),
            ("ForOne", false),
            ("ForOutput", true),
            ("CanGreet", true),
            ("Greeter", true),
            ("CanUpcast", false),
        ] {
            let trait_did = trait_named(tcx, name);
            assert_eq!(is_blanket_trait(tcx, trait_did), expected, "`{name}`");
        }
    });
}
