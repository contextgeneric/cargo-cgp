//! The method calls at a place of a program.

use cargo_cgp_rustc_method_calls::method_calls_at;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_span::{BytePos, Span};

/// A call with a call as its receiver, one with a call as an argument, and code beside them.
const SOURCE: &str = "\
    pub fn longest(text: &str, other: &str) -> usize {\n\
        let kept = 1usize;\n\
        text.trim().len().max(other.len() + kept)\n\
    }";

/// The place of the one `text` in the program.
fn place(start: BytePos, text: &str) -> Span {
    assert_eq!(SOURCE.matches(text).count(), 1, "one `{text}`");
    let at = SOURCE.find(text).expect("the text is there");
    let offset = |bytes: usize| start + BytePos(u32::try_from(bytes).expect("a short source"));
    Span::with_root_ctxt(offset(at), offset(at + text.len()))
}

// Property: a caret is about each call that it overlaps, unless it lies strictly inside the
//   receiver or an argument of the call. A whole argument is about the call.
#[test]
fn a_caret_is_about_the_calls_that_it_is_not_deeper_in() {
    with_tcx(SOURCE, |tcx| {
        let start = tcx.hir_root_module().spans.inner_span.lo();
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
            let calls = method_calls_at(tcx, &[place(start, text)]);
            let mut methods: Vec<_> = calls.iter().map(|call| call.method.to_string()).collect();
            let mut expected: Vec<_> = expected.iter().map(|name| name.to_string()).collect();
            methods.sort();
            expected.sort();
            assert_eq!(methods, expected, "`{text}`");
        }
    });
}

// Property: a call comes with its receiver apart from its arguments, and one of several carets is
//   enough.
#[test]
fn a_call_has_its_receiver_and_its_arguments() {
    with_tcx(SOURCE, |tcx| {
        let start = tcx.hir_root_module().spans.inner_span.lo();
        let carets = [place(start, "let kept = 1usize"), place(start, "max")];
        let [call] = &method_calls_at(tcx, &carets)[..] else {
            panic!("one call");
        };
        assert_eq!(call.receiver.span, place(start, "text.trim().len()"));
        let args: Vec<_> = call.args.iter().map(|arg| arg.span).collect();
        assert_eq!(args, [place(start, "other.len() + kept")]);
    });
}
