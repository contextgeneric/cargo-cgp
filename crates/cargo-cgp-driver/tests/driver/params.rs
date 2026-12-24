//! The question of whether a type is, or holds, a parameter, answered by the compiler's context.

use cargo_cgp_facts::CanRecognizeParam as _;

use crate::driver::subject::with_subject;

// Property: a type parameter is one itself, and a type holds a parameter also when that is a
//   lifetime or a constant, at any depth.
#[test]
fn a_parameter_is_told_from_a_type_that_holds_one() {
    for (alias, is_param, holds) in [
        ("Subject<T> = T", true, true),
        ("Subject<T> = Vec<Vec<T>>", false, true),
        ("Subject<'a> = &'a u8", false, true),
        ("Subject<const N: usize> = [u8; N]", false, true),
        ("Subject = Vec<u8>", false, false),
        ("Subject = &'static u8", false, false),
    ] {
        with_subject("", alias, |cx, ty, _| {
            assert_eq!(cx.is_type_param(ty), is_param, "`{alias}` is a parameter");
            assert_eq!(cx.holds_param(ty), holds, "`{alias}` holds a parameter");
        });
    }
}
