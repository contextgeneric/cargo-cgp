//! What the arguments of a call say about the types of its function.

use cargo_cgp_rustc_exprs::{ExprTyper, argument_ty, call_fixed_arguments};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::TypingMode;

use crate::rustc_exprs::support::{arguments_of, shown};

// Property: an argument that is a parameter of the function around the call has the type that the
//   signature declares, where the typer alone reads none.
#[test]
fn an_argument_can_be_a_parameter_of_a_generic_type() {
    let source = "
        pub fn take<A, B>(_first: A, _second: B, _third: u8) {}
        pub fn hold<T>(item: T, lent: &Vec<T>) { let made = 1; take(item, lent, made); }";
    with_tcx(source, |tcx| {
        let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
        let [item, lent, made] = arguments_of(tcx, "take") else {
            panic!("the call has three arguments");
        };
        for (argument, expected) in [(item, Some("T")), (lent, Some("&Vec<T>")), (made, None)] {
            assert_eq!(ExprTyper::new(&infcx).ty(argument), None);
            let read = argument_ty(&infcx, argument).map(shown);
            assert_eq!(read.as_deref(), expected);
        }
    });
}

// Property: a call fixes a parameter of the trait by an argument that holds it. A reference to an
//   array serves for one to a slice. A parameter stays open when the arguments do not tell it, and
//   when its type has a lifetime.
#[test]
fn a_call_fixes_what_its_arguments_hold() {
    for (arguments, expected) in [
        ("&[1_u8], 2", Some("u8")),
        ("&[1], 2_u8", Some("u8")),
        ("&[1], 2", None),
        ("&[\"a\"], \"b\"", None),
    ] {
        let source = format!(
            "pub trait CanSum<T> {{ fn sum(&self, items: &[T], start: T); }}
            pub struct App;
            impl<T> CanSum<T> for App {{ fn sum(&self, _items: &[T], _start: T) {{}} }}
            pub fn run() {{ App.sum({arguments}); }}"
        );
        with_tcx(&source, |tcx| {
            let trait_did = trait_named(tcx, "CanSum");
            let method = tcx.associated_item_def_ids(trait_did)[0];
            // The first parameter of a trait is `Self`.
            let params = &tcx.generics_of(trait_did).own_params[1..];
            let written = arguments_of(tcx, "sum");
            let fixed = call_fixed_arguments(tcx, method, &[], written, 1, params);
            let read: Vec<_> = fixed.into_iter().map(|ty| ty.map(shown)).collect();
            assert_eq!(read, [expected.map(str::to_owned)], "`{arguments}`");
        });
    }
}
