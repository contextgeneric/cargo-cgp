//! The questions on a composite's steps, answered by the compiler's context.

use cargo_cgp_builder_mistakes::{CanListOutputTraits as _, CanRecognizeCompositeImpl as _};
use cargo_cgp_facts::{CanListBoundedTypes as _, CanNameItem as _};

use crate::rustc_builder_mistakes::support::{trait_named, with_items};

/// A context with two steps.
const APP: &str = "
    #[derive(CgpData)]
    pub struct App { pub one: u8, pub two: u16 }
    #[cgp_fn] #[builder(one => build_one)] pub fn load_one(&self) -> u8 { 1 }
    #[cgp_fn] #[builder(two => build_two)] pub fn load_two(&self) -> u16 { 2 }";

// Property: the impl that `#[cgp_builder]` writes is a composite's, by a path as well. One under
//   another name of the macro, the impl of a step or a function, and an impl by hand are not, and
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
            ("BuildRenamed", false),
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

// Property: a trait gives a type when a bound of the impl sets its associated type to exactly that
//   one, whatever type the bound is on and whatever the associated type is called. The trait is the
//   one that declares the type, and it is listed once for each such bound.
#[test]
fn a_type_is_given_by_the_bounds_that_set_it() {
    let items = "
        pub trait First { type Output; }
        pub trait Second { type Made; }
        pub trait Sub: First {}
        pub trait Go { fn go(&self); }
        pub struct Holder<A, B, C>(pub A, pub B, pub C);
        impl<A: First<Output = C> + Clone, B, C> Go for Holder<A, B, C>
        where
            B: Second<Made = C> + First<Output = Vec<C>>,
            Vec<A>: Sub<Output = C>,
            C: First,
        {
            fn go(&self) {}
        }";
    with_items(items, |cx, _| {
        let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, "Go"));
        let impl_did = impls.next().expect("the trait has an impl");
        let types = |name: &str| cx.types_bounded_by(impl_did, trait_named(cx.tcx, name));
        let given = |ty| {
            let traits = cx.output_traits(impl_did, ty);
            let names = traits.into_iter().map(|trait_did| cx.item_name(trait_did));
            names.collect::<Vec<_>>()
        };
        let of_first = types("First");
        let ty = |text: &str| {
            let mut found = of_first.iter().filter(|ty| ty.to_string() == text);
            *found.next().expect("the type is bounded by `First`")
        };
        assert_eq!(given(ty("C")), ["First", "Second", "First"]);
        assert_eq!(given(ty("A")), [""; 0]);
    });
}

// Property: a composite's own bounds come before those of its chain, and each step gives the output
//   that the chain names for it.
// Concern: a decision takes the first of the types that the impl bounds by a step.
// Handled: it passes over a type that no step gives, such as `Extra` here, as its own tests hold.
#[test]
fn the_bounds_of_a_composite_have_an_order() {
    let items = format!(
        "{APP}
        #[cgp_builder]
        #[use_builder(BuildOne => WithOne, BuildTwo => Built)]
        pub fn build_both<Extra>(self, _extra: Extra) -> Built
        where Extra: BuildTwo {{ self.build_one().build_two() }}"
    );
    with_items(&items, |cx, _| {
        let trait_did = trait_named(cx.tcx, "BuildBoth");
        let mut impls = cx.tcx.all_impls(trait_did);
        let impl_did = impls.next().expect("the composite has an impl");
        let bounded = cx.types_bounded_by(impl_did, trait_named(cx.tcx, "BuildTwo"));
        let texts: Vec<_> = bounded.iter().map(ToString::to_string).collect();
        assert_eq!(texts, ["Extra", "WithOne"]);
        let given = cx.output_traits(impl_did, bounded[1]);
        assert_eq!(given, [trait_named(cx.tcx, "BuildOne")]);
        assert_eq!(cx.output_traits(impl_did, bounded[0]), []);
    });
}
