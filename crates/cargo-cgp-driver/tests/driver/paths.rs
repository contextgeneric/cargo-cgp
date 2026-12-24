//! The questions on a path, on its spelling, and on what ends it, answered by the compiler's
//! context.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_facts::{CanDecodeSymbol as _, CanRecognizeNil as _, CanSplitPath as _};
use cargo_cgp_wiring::CanRenderPath as _;
use rustc_middle::ty::Ty;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::subject::with_subject;

/// The segments that `path` splits into one after the other, each as the program writes it, and the
/// type that does not split.
fn segments<'tcx>(cx: RustcCx<'_, 'tcx>, path: Ty<'tcx>) -> (Vec<String>, String) {
    let shown = |ty: Ty<'tcx>| with_forced_trimmed_paths!(ty.to_string());
    let mut segments = Vec::new();
    let mut rest = path;
    while let Some((segment, tail)) = cx.split_path(rest) {
        segments.push(cx.decode_symbol(segment).unwrap_or_else(|| shown(segment)));
        rest = tail;
    }
    (segments, shown(rest))
}

// Property: the property of `CanSplitPath`, on a path of one segment and on one of several, with
//   names and types among them.
#[test]
fn a_path_splits_into_its_segments() {
    for (path, expected) in [
        ("@app", vec!["app"]),
        ("@app.String.u8", vec!["app", "String", "u8"]),
    ] {
        with_subject("", &format!("Subject = Path!({path})"), |cx, ty, _| {
            let (found, end) = segments(cx, ty);
            assert_eq!(found, expected, "the segments of `{path}`");
            assert_eq!(end, "Nil", "the end of `{path}`");
        });
    }
}

// Property: a path that ends in a type parameter, as the key of an `@`-entry does, splits up to the
//   parameter.
#[test]
fn a_path_with_an_open_end_splits_up_to_it() {
    let items = "use cgp::core::base::types::PathCons;";
    let alias = "Subject<Rest> = PathCons<String, PathCons<u8, Rest>>";
    with_subject(items, alias, |cx, ty, _| {
        let expected = (
            vec!["String".to_owned(), "u8".to_owned()],
            "Rest".to_owned(),
        );
        assert_eq!(segments(cx, ty), expected);
    });
}

// Property: a type that is no path does not split, a list and a program's own `PathCons` included.
#[test]
fn a_type_that_is_no_path_does_not_split() {
    let items = "pub struct PathCons<Head, Tail>(pub Head, pub Tail);";
    for ty in [
        "u8",
        "Symbol!(\"app\")",
        "Product![String, u8]",
        "PathCons<String, u8>",
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.split_path(subject), None, "splitting `{ty}`");
        });
    }
}

// Property: exactly CGP's empty list is `Nil`, and neither a longer list, the empty sum, nor a
//   program's own `Nil` is.
#[test]
fn only_the_empty_list_is_nil() {
    let items = "pub mod own { pub struct Nil; }";
    for (ty, expected) in [
        ("Product![]", true),
        ("cgp::core::field::types::Nil", true),
        ("Product![u8]", false),
        ("Sum![]", false),
        ("own::Nil", false),
        ("()", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.is_nil(subject), expected, "`{ty}`");
        });
    }
}

// Property: a path is spelled as a program writes it, and what ends a path as one without a
//   segment. A type that is no path has no spelling, and neither has a path with a capitalized
//   name.
#[test]
fn a_path_is_spelled_as_a_program_writes_it() {
    for (ty, expected) in [
        ("Path!(@app.String)", Some("@app.String")),
        ("cgp::core::field::types::Nil", Some("@")),
        (
            "PathCons<Symbol!(\"App\"), cgp::core::field::types::Nil>",
            None,
        ),
        ("String", None),
        ("u8", None),
    ] {
        let items = "use cgp::core::base::types::PathCons;";
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            let spelled = with_forced_trimmed_paths!(cx.render_path(subject));
            assert_eq!(spelled.as_deref(), expected, "`{ty}`");
        });
    }
}
