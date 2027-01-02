//! The method calls at a place of a program.

use cargo_cgp_rustc_method_calls::method_calls_at;
use cargo_cgp_rustc_testing::{place_of, with_tcx};

/// A call with a call as its receiver, one with a call as an argument, and code beside them.
const SOURCE: &str = "\
    pub fn longest(text: &str, other: &str) -> usize {\n\
        let kept = 1usize;\n\
        text.trim().len().max(other.len() + kept)\n\
    }";

// Property: a caret is about each call that it overlaps, unless it lies strictly inside the
//   receiver or an argument of the call. A whole argument is about the call. A call comes before
//   the calls inside it.
#[test]
fn a_caret_is_about_the_calls_that_it_is_not_deeper_in() {
    with_tcx(SOURCE, |tcx| {
        for (text, expected) in [
            ("max", &["max"][..]),
            ("trim", &["trim"]),
            ("other.len() + kept", &["max", "len"]),
            ("+ kept", &[]),
            ("other.len()", &["len"]),
            (
                "text.trim().len().max(other.len() + kept)",
                &["max", "len", "trim", "len"],
            ),
            ("let kept = 1usize", &[]),
        ] {
            let calls = method_calls_at(tcx, &[place_of(tcx, SOURCE, text)]);
            let methods: Vec<_> = calls.iter().map(|call| call.method.to_string()).collect();
            assert_eq!(methods, expected, "`{text}`");
        }
    });
}

// Property: a call comes with its receiver apart from its arguments, and one of several carets is
//   enough.
#[test]
fn a_call_has_its_receiver_and_its_arguments() {
    with_tcx(SOURCE, |tcx| {
        let carets = [
            place_of(tcx, SOURCE, "let kept = 1usize"),
            place_of(tcx, SOURCE, "max"),
        ];
        let [call] = &method_calls_at(tcx, &carets)[..] else {
            panic!("one call");
        };
        assert_eq!(
            call.receiver.span,
            place_of(tcx, SOURCE, "text.trim().len()")
        );
        let args: Vec<_> = call.args.iter().map(|arg| arg.span).collect();
        assert_eq!(args, [place_of(tcx, SOURCE, "other.len() + kept")]);
    });
}
