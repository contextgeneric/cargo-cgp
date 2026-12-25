//! `CanRenderPath` on the compiler's context, over types that the compiler built.

use cargo_cgp_wiring::CanRenderPath as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::subject::with_subject;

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
