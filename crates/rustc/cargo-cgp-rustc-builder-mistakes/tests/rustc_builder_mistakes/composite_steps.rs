//! The questions on a composite's steps, answered by the compiler's context.

use cargo_cgp_builder_mistakes::{CanListOutputBounds as _, CanRecognizeCompositeImpl as _};
use cargo_cgp_facts::CanNameItem as _;

use crate::rustc_builder_mistakes::support::{ReaderCx, trait_named, with_items};

/// A context with two steps.
const APP: &str = "
    #[derive(CgpData)]
    pub struct App { pub one: u8, pub two: u16 }
    #[cgp_fn] #[builder(one => build_one)] pub fn load_one(&self) -> u8 { 1 }
    #[cgp_fn] #[builder(two => build_two)] pub fn load_two(&self) -> u16 { 2 }";

// Property: the impl that `#[cgp_builder]` writes is a composite's, by a path and under another
//   name of the macro as well. The impl of a step or a function and an impl by hand are not, and
//   neither is an impl of another crate.
#[test]
fn a_composite_is_known_by_its_macro() {
    let items = format!(
        "{APP}
        use cgp::prelude::cgp_builder as chain;
        #[cgp_builder]
        #[use_builder(BuildOne => WithOne, BuildTwo => Built)]
        pub fn build_plain(self) -> Built {{ self.build_one().build_two() }}
        #[cgp::prelude::cgp_builder]
        #[use_builder(BuildOne => WithOne, BuildTwo => Built)]
        pub fn build_by_path(self) -> Built {{ self.build_one().build_two() }}
        #[chain]
        #[use_builder(BuildOne => WithOne, BuildTwo => Built)]
        pub fn build_renamed(self) -> Built {{ self.build_one().build_two() }}
        pub trait BuildByHand {{ type Output; fn build_by_hand(self) -> Self::Output; }}
        impl<Context, WithOne, Built> BuildByHand for Context
        where Context: BuildOne<Output = WithOne>, WithOne: BuildTwo<Output = Built> {{
            type Output = Built;
            fn build_by_hand(self) -> Built {{ self.build_one().build_two() }}
        }}"
    );
    with_items(&items, |cx, _| {
        for (name, expected) in [
            ("BuildPlain", true),
            ("BuildByPath", true),
            ("BuildRenamed", true),
            ("BuildOne", false),
            ("LoadOne", false),
            ("BuildByHand", false),
            ("Clone", false),
        ] {
            let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
            let impl_did = impls.next().expect("the trait has an impl");
            assert_eq!(cx.is_composite_impl(impl_did), expected, "`{name}`");
        }
    });
}

/// The bounds with an output of the first impl of the trait `name`, as `Input: Trait = Output`.
fn output_bounds(cx: ReaderCx<'_>, name: &str) -> Vec<String> {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
    let impl_did = impls.next().expect("the trait has an impl");
    let bounds = cx.output_bounds(impl_did).into_iter();
    bounds
        .map(|(trait_did, on, set)| format!("{on}: {} = {set}", cx.item_name(trait_did)))
        .collect()
}

// Property: each bound that sets an associated type to a type is listed once, with the type that it
//   is on, whatever the associated type is called. The trait is the one that declares the type. A
//   bound that sets none is left out.
// Concern: a bound over every lifetime holds types that name the lifetime.
// Handled: it is listed as any other, and its types print.
#[test]
fn the_bounds_that_set_a_type_are_listed() {
    let items = "
        pub trait First { type Output; }
        pub trait Second { type Made; }
        pub trait Lent<'a> { type Output; }
        pub trait Sub: First {}
        pub trait Go { fn go(&self); }
        pub struct Holder<A, B, C>(pub A, pub B, pub C);
        impl<A: First<Output = C> + Clone, B, C> Go for Holder<A, B, C>
        where
            B: Second<Made = C> + First<Output = Vec<C>>,
            Vec<A>: Sub<Output = C>,
            C: First,
            for<'a> B: Lent<'a, Output = &'a str>,
        {
            fn go(&self) {}
        }";
    with_items(items, |cx, _| {
        let mut bounds = output_bounds(cx, "Go");
        bounds.sort();
        let expected = [
            "A: First = C",
            "B: First = std::vec::Vec<C>",
            "B: Lent = &'a str",
            "B: Second = C",
            "std::vec::Vec<A>: First = C",
        ];
        assert_eq!(bounds, expected);
    });
}

// Property: each step of a composite's chains is a bound with an output, on the output of the step
//   before it. A bound of the composite's own that names no output is left out.
#[test]
fn the_chains_of_a_composite_are_listed() {
    let items = format!(
        "{APP}
        #[cgp_builder]
        #[use_builder(BuildOne => WithOne, BuildTwo => Built)]
        #[use_builder(BuildTwo => WithTwo, BuildOne => Built)]
        pub fn build_both<Extra>(self, _extra: Extra) -> Built
        where Extra: BuildTwo {{ self.build_one().build_two() }}"
    );
    with_items(&items, |cx, _| {
        let expected = [
            "__Context__: BuildOne = WithOne",
            "WithOne: BuildTwo = Built",
            "__Context__: BuildTwo = WithTwo",
            "WithTwo: BuildOne = Built",
        ];
        assert_eq!(output_bounds(cx, "BuildBoth"), expected);
    });
}
