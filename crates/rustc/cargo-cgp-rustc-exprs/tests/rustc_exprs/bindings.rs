//! What declares the variable that an expression names: a parameter of a function, or the
//! annotation of a `let`.

use cargo_cgp_rustc_exprs::{
    binding_let_annotation, local_binding, lower_hir_ty, param_declared_input,
};
use cargo_cgp_rustc_testing::with_tcx;

use crate::rustc_exprs::support::{arguments_of, shown};

/// Functions that pass a variable on, each to a function of its own.
const SOURCE: &str = "
    pub struct Coin;
    pub struct Tagged(pub u8);
    pub fn direct<T>(_: T) {} pub fn copied<T>(_: T) {} pub fn noted<T>(_: T) {}
    pub fn again<T>(_: T) {} pub fn made<T>(_: T) {} pub fn inner<T>(_: T) {}
    pub fn taken<T>(_: T) {} pub fn later<T>(_: T) {} pub fn value<T>(_: T) {}
    pub fn probe<T>(coin: &Coin, item: T, Tagged(part): Tagged) {
        direct(item);
        let copy = coin;
        let copy = copy;
        copied(copy);
        let note: &Coin = copy;
        noted(note);
        let repeat = note;
        again(repeat);
        let fresh = Coin;
        made(fresh);
        let run = |closed: u8| inner(closed);
        run(1);
        taken(part);
        value(Coin);
    }
    pub async fn wait(coin: &Coin) { later(coin); }";

// Property: a variable leads to the parameter that it is or copies, through each `let` without an
//   annotation, or else to the first annotation on the way. A variable that starts anywhere else,
//   as with a new value, a closure's parameter, or a part of a pattern, leads to neither.
// Concern: the body of an `async` function sees its parameter through a `let` that the compiler
//   adds.
// Handled: that `let` has no annotation, so it is followed as one of the program is.
#[test]
fn a_variable_leads_to_what_declares_it() {
    with_tcx(SOURCE, |tcx| {
        for (function, parameter, annotation) in [
            ("direct", Some("T"), None),
            ("copied", Some("&Coin"), None),
            ("noted", None, Some("&Coin")),
            ("again", None, Some("&Coin")),
            ("made", None, None),
            ("inner", None, None),
            ("taken", None, None),
            ("later", Some("&Coin"), None),
        ] {
            let binding = local_binding(&arguments_of(tcx, function)[0]).expect("a variable");
            let declared = param_declared_input(tcx, binding).map(shown);
            assert_eq!(
                declared.as_deref(),
                parameter,
                "the parameter of `{function}`"
            );
            let written = binding_let_annotation(tcx, binding)
                .map(|written| shown(lower_hir_ty(tcx, written).expect("a common type")));
            assert_eq!(
                written.as_deref(),
                annotation,
                "the annotation of `{function}`"
            );
        }
        assert_eq!(local_binding(&arguments_of(tcx, "value")[0]), None);
    });
}
