//! `CanFindCallTraits` on the compiler's context, over the traits of a program and of CGP.

use cargo_cgp_facts::{CallTrait, CanFindCallTraits as _};
use cargo_cgp_rustc_method_traits::trait_items_named;
use rustc_middle::ty;
use rustc_span::Symbol;

use crate::rustc_method_traits::support::with_subject;

/// Traits that declare a method `serve`: a blanket trait before two components and one after them,
/// a provider trait with each component, an ordinary trait with an impl for every type, and a
/// component whose `serve` takes no receiver. One more component shares a method with one of CGP's.
const SHOP: &str = "#[cgp_fn(CanRunAll)]\n\
                    #[uses(CanRunOne)]\n\
                    pub fn serve(&self) {}\n\
                    #[cgp_component(OneRunner)]\n\
                    pub trait CanRunOne { fn serve(&self); }\n\
                    #[cgp_component(OtherRunner)]\n\
                    pub trait CanRunOther { fn serve(&self, other: u8); }\n\
                    #[cgp_component(StaticRunner)]\n\
                    pub trait CanRunStatic { fn serve(); }\n\
                    pub trait Plain { fn serve(&self); }\n\
                    impl<T: Clone> Plain for T { fn serve(&self) {} }\n\
                    #[cgp_fn(CanRunAgain)]\n\
                    #[uses(CanRunOne)]\n\
                    pub fn serve(&self) {}\n\
                    #[cgp_component(OwnComputer)]\n\
                    pub trait CanComputeOwn { fn compute(&self); }";

/// Check the traits that the compiler's context finds for a call of `method`, in their order.
fn check_traits(method: &str, expected: &[(&str, CallTrait)]) {
    with_subject(SHOP, "Subject = u8", |cx, _, _| {
        let found = cx.call_traits(method);
        for &(trait_did, method_did, _) in &found {
            assert_eq!(cx.tcx.parent(method_did), trait_did);
            assert_eq!(cx.tcx.item_name(method_did).as_str(), method);
        }
        let names: Vec<_> = found
            .iter()
            .map(|&(trait_did, _, kind)| (cx.tcx.item_name(trait_did).to_string(), kind))
            .collect();
        let expected: Vec<_> = expected
            .iter()
            .map(|&(name, kind)| (name.to_owned(), kind))
            .collect();
        assert_eq!(names, expected, "the traits of `{method}`");
    });
}

// Property: every component with such a method comes before every blanket trait, each kind in the
//   order of the source. A trait that is neither, or whose function takes no receiver, is left out.
#[test]
fn components_come_before_blanket_traits() {
    check_traits(
        "serve",
        &[
            ("CanRunOne", CallTrait::Consumer),
            ("CanRunOther", CallTrait::Consumer),
            ("CanRunAll", CallTrait::Blanket),
            ("CanRunAgain", CallTrait::Blanket),
        ],
    );
}

// Property: a method of an ordinary trait, of a blanket trait of CGP's own, or of no trait has
//   none, and a component of CGP's has its method, after one of the program.
#[test]
fn only_a_trait_of_cgp_counts() {
    check_traits("into", &[]);
    check_traits("upcast", &[]);
    check_traits("no_such_method", &[]);
    check_traits(
        "compute",
        &[
            ("CanComputeOwn", CallTrait::Consumer),
            ("CanCompute", CallTrait::Consumer),
        ],
    );
}

// Property: the traits with an item of the name that the caller accepts are listed with that item,
//   whichever kind the item is.
#[test]
fn a_trait_is_found_by_an_item_that_the_caller_accepts() {
    let items = "pub trait Kept { type Held; fn held_by(); }\n\
                 pub trait Shown { fn Held(&self); }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let found = |accepts: fn(&ty::AssocItem) -> bool| -> Vec<_> {
            trait_items_named(cx.tcx, Symbol::intern("Held"), accepts)
                .map(|(trait_did, item_did)| {
                    assert_eq!(cx.tcx.parent(item_did), trait_did);
                    cx.tcx.item_name(trait_did).to_string()
                })
                .collect()
        };
        assert_eq!(found(|_| true), ["Kept", "Shown"]);
        assert_eq!(
            found(|item| matches!(item.kind, ty::AssocKind::Type { .. })),
            ["Kept"]
        );
        assert_eq!(found(|_| false), Vec::<String>::new());
    });
}
