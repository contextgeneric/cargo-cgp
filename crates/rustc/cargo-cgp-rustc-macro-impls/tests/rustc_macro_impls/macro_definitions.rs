//! The telling of what a macro of CGP wrote by the macro's definition.

use cargo_cgp_rustc_macro_impls::{is_cgp_definition_impl, is_from_macro_of_cgp};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

// Property: an item comes from a macro of CGP by the macro's definition and its own name, whatever
//   the program calls the macro. One that the program writes, by hand or by a macro of its own of
//   the same name, does not.
// Concern: a renaming import hides a macro of CGP from a comparison of the called name.
// Handled: this reader compares the definition. `is_cgp_definition_impl` compares the called name,
//   and misses the macro then.
#[test]
fn a_macro_is_known_by_its_definition() {
    let program = "
        pub mod renamed {
            use cgp::prelude::{*, cgp_fn as function};
            #[function]
            pub fn wave(&self) {}
        }
        pub mod own {
            macro_rules! cgp_fn { ($name:ident) => {
                pub trait $name {}
                impl<T> $name for T {}
            } }
            cgp_fn!(Nod);
        }
        pub trait Plain {}
        impl<T> Plain for T {}";
    with_tcx(program, |tcx| {
        for (name, expected) in [("Wave", true), ("Nod", false), ("Plain", false)] {
            let impl_did = tcx.all_impls(trait_named(tcx, name)).next();
            let impl_did = impl_did.expect("an impl");
            let span = tcx.def_span(impl_did);
            let found = is_from_macro_of_cgp(tcx, span, |name| name == "cgp_fn");
            assert_eq!(found, expected, "the impl of `{name}`");
            assert!(!is_from_macro_of_cgp(tcx, span, |name| name == "cgp_impl"));
            assert!(
                !is_cgp_definition_impl(tcx, impl_did),
                "`{name}` by its call"
            );
        }
    });
}
