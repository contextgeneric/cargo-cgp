//! `CanReadRedirect` on the compiler's context, over types that the compiler built.

use cargo_cgp_facts::CanReadRedirect as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::driver::subject::with_subject;

/// Check the path that the compiler's context reads off the type of `alias`.
fn check_path(alias: &str, expected: Option<&str>) {
    let items = "use cgp::core::base::types::PathCons;\n\
                 use cgp::core::component::RedirectLookup;\n\
                 pub struct App;";
    with_subject(items, alias, |cx, ty, _| {
        let path = with_forced_trimmed_paths!(cx.redirect_path(ty));
        assert_eq!(path.as_deref(), expected, "the path of `{alias}`");
    });
}

// Property: a redirect gives its path as a program writes it, with the name of a parameter.
#[test]
fn a_redirect_reads_as_its_path() {
    check_path(
        "Subject = RedirectLookup<App, Path!(@app.String.u8)>",
        Some("@app.String.u8"),
    );
    check_path(
        "Subject<Key> = RedirectLookup<App, PathCons<Vec<String>, PathCons<Key, cgp::core::field::types::Nil>>>",
        Some("@Vec<String>.Key"),
    );
    check_path(
        "Subject<__Wildcard__> = RedirectLookup<App, PathCons<App, __Wildcard__>>",
        Some("@App"),
    );
}

// Property: a provider has no path, and neither has a redirect along a type that is none.
#[test]
fn another_type_has_no_path() {
    check_path("Subject = App", None);
    check_path("Subject = Path!(@app.String)", None);
    check_path("Subject = RedirectLookup<App, String>", None);
}
