//! The cause that a source error without an error kind is, with its fix, over a program given as
//! lists.

use cargo_cgp_errors::FormatTrait::{Debug, Display};
use cargo_cgp_errors::{CanNameSourceCause as _, ErrorKindFix, ErrorRoute, SourceWithoutErrorKind};

use super::fact_cx::TestTy::{List, Named, Redirect};
use super::fact_cx::{TestBound, TestFactCx, TestTy};

/// The bound that `source` has an error kind.
fn kind(source: &'static str) -> TestBound {
    on_app(Named(source), "ErrorImplKind")
}

/// The bound that `ty` implements `trait_name` for `App`.
fn on_app(ty: TestTy, trait_name: &'static str) -> TestBound {
    TestBound {
        ty,
        trait_name,
        context: Named("App"),
    }
}

/// The cause of `source`, which the provider `Raise` raises on `App`.
fn cause(cx: &TestFactCx, source: &'static str) -> Option<SourceWithoutErrorKind> {
    let raiser = on_app(Named("Raise"), "ErrorRaiser");
    cx.source_cause(kind(source), Some(raiser), Named("App"))
}

/// The cause that `source` has no error kind on `App`.
fn no_kind(source: &str, fix: ErrorKindFix) -> Option<SourceWithoutErrorKind> {
    Some(SourceWithoutErrorKind {
        source: source.to_owned(),
        context: "App".to_owned(),
        fix,
    })
}

// Property: the fix says whether the program defines the source, and names `Display` where it
//   formats the source, else `Debug` where that does.
#[test]
fn a_source_is_named_with_the_trait_that_formats_it() {
    let formats = vec![
        ("Shown", Display),
        ("Dumped", Debug),
        ("Both", Debug),
        ("Both", Display),
    ];
    let cx = TestFactCx {
        local: vec!["Mute", "Both"],
        formats,
        ..TestFactCx::default()
    };
    for (source, local, format) in [
        ("Shown", false, Some(Display)),
        ("Dumped", false, Some(Debug)),
        ("Both", true, Some(Display)),
        ("Mute", true, None),
    ] {
        let fix = ErrorKindFix {
            local,
            format,
            route: None,
        };
        assert_eq!(cause(&cx, source), no_kind(source, fix), "`{source}`");
    }
}

/// Check the route of `Raise` on `App` in a program with the entries `entries`.
fn check_route(
    entries: &[(&'static str, &'static str, Option<TestTy>)],
    route: Option<ErrorRoute>,
) {
    let cx = TestFactCx {
        entries: entries.to_vec(),
        ..TestFactCx::default()
    };
    let fix = ErrorKindFix {
        route,
        ..ErrorKindFix::default()
    };
    assert_eq!(cause(&cx, "Mute"), no_kind("Mute", fix), "{entries:?}");
}

/// The key of the error raiser.
const KEY: &str = "ErrorRaiserComponent";

// Property: the route is the path of a redirect, or the key with the raiser that it names. The
//   first entry of the key on the context decides, past the entries of other keys, of other tables,
//   and those that name nothing.
#[test]
fn the_entry_of_the_key_gives_the_route() {
    let raise = Some(Named("Raise"));
    let redirect = Some(Redirect(Some("@app.errors")));
    let bare = ErrorRoute::BareKey {
        component: KEY.to_owned(),
        provider: "Raise".to_owned(),
    };
    let path = ErrorRoute::Redirect {
        path: "@app.errors".to_owned(),
    };
    check_route(&[("App", KEY, raise)], Some(bare.clone()));
    check_route(&[("App", KEY, redirect)], Some(path.clone()));
    for passed in [
        ("App", "ErrorTypeProviderComponent", redirect),
        ("Table", KEY, redirect),
        ("App", KEY, None),
    ] {
        check_route(&[passed, ("App", KEY, raise)], Some(bare.clone()));
    }
    let both = [("App", KEY, redirect), ("App", KEY, raise)];
    check_route(&both, Some(path));
}

// Property: the source and the context read as a message writes them, with a list as its macro. The
//   raiser keeps the compiler's form, which the text passes over the whole message rewrite.
#[test]
fn a_list_reads_as_its_macro_in_the_source_and_the_context() {
    let cx = TestFactCx {
        entries: vec![("App", KEY, Some(List("Raise")))],
        ..TestFactCx::default()
    };
    let unmet = on_app(List("u8"), "ErrorImplKind");
    let on = |context| TestBound {
        context,
        ..on_app(List("Raise"), "ErrorRaiser")
    };
    let route = ErrorRoute::BareKey {
        component: KEY.to_owned(),
        provider: "Cons<Raise, Nil>".to_owned(),
    };
    let fix = ErrorKindFix {
        route: Some(route),
        ..ErrorKindFix::default()
    };
    let found = cx.source_cause(unmet, Some(on(Named("App"))), Named("App"));
    assert_eq!(found, no_kind("Product![u8]", fix));
    let found = cx.source_cause(unmet, Some(on(List("App"))), Named("App"));
    let context = found.map(|cause| cause.context);
    assert_eq!(context.as_deref(), Some("Product![App]"));
}

// Concern: the obligation above a source can be that of the redirect itself, which the entry then
//   names as a bare key names its raiser.
// Handled: the path is read first, so the route stays the one that a `help` can extend.
#[test]
fn a_redirect_that_is_the_raiser_gives_its_path() {
    let redirect = Redirect(Some("@app.errors"));
    let cx = TestFactCx {
        entries: vec![("App", KEY, Some(redirect))],
        ..TestFactCx::default()
    };
    let raiser = on_app(redirect, "ErrorRaiser");
    let found = cx.source_cause(kind("Mute"), Some(raiser), Named("App"));
    let path = "@app.errors".to_owned();
    let fix = ErrorKindFix {
        route: Some(ErrorRoute::Redirect { path }),
        ..ErrorKindFix::default()
    };
    assert_eq!(found, no_kind("Mute", fix));
}

// Property: no route is given without an entry of the key, where the entry names another provider,
//   and where its path has no spelling. A later entry does not stand in for such a first one.
#[test]
fn another_entry_gives_no_route() {
    let raise = ("App", KEY, Some(Named("Raise")));
    check_route(&[], None);
    check_route(&[("App", "Raise", Some(Named("Raise")))], None);
    for delegate in [Named("Table"), Redirect(None)] {
        let entry = ("App", KEY, Some(delegate));
        check_route(&[entry], None);
        check_route(&[entry, raise], None);
    }
}

// Property: a bound on the kind is the cause wherever it stands, for the context that the failure
//   is about. Only a raiser above it gives a route.
#[test]
fn an_error_kind_is_the_cause_below_any_requirement() {
    let cx = TestFactCx {
        entries: vec![("App", KEY, Some(Named("Raise")))],
        ..TestFactCx::default()
    };
    for parent in [
        None,
        Some(on_app(Named("Raise"), "ErrorWrapper")),
        Some(on_app(Named("Raise"), "Classifier")),
    ] {
        let found = cx.source_cause(kind("Mute"), parent, Named("App"));
        let expected = no_kind("Mute", ErrorKindFix::default());
        assert_eq!(found, expected, "below {parent:?}");
    }
    let raised = cause(&cx, "Mute").and_then(|cause| cause.fix.route);
    assert!(raised.is_some(), "the raiser has a route");
}

// Property: a bound on another trait is no source error, below a raiser or not.
#[test]
fn another_trait_is_no_source_error() {
    let cx = TestFactCx::default();
    let clone = on_app(Named("Mute"), "Clone");
    for parent in [None, Some(on_app(Named("Raise"), "ErrorRaiser"))] {
        let found = cx.source_cause(clone, parent, Named("App"));
        assert_eq!(found, None, "below {parent:?}");
    }
}

// Concern: a provider of one context can raise an error on another one, and a route from the
//   entries of the first would name an entry that does not take part.
// Handled: below a raiser, the context and the route are those of the raiser's own obligation.
#[test]
fn a_raiser_of_another_context_gives_that_ones_route() {
    let cx = TestFactCx {
        entries: vec![
            ("App", KEY, Some(Redirect(Some("@app.errors")))),
            ("Backend", KEY, Some(Named("Raise"))),
        ],
        ..TestFactCx::default()
    };
    let raiser = TestBound {
        context: Named("Backend"),
        ..on_app(Named("Raise"), "ErrorRaiser")
    };
    let found = cx
        .source_cause(kind("Mute"), Some(raiser), Named("App"))
        .expect("a cause");
    assert_eq!(found.context, "Backend");
    let route = ErrorRoute::BareKey {
        component: KEY.to_owned(),
        provider: "Raise".to_owned(),
    };
    assert_eq!(found.fix.route, Some(route));
}

// Concern: where `ConfigError` lacks `Error`, a `Box<ConfigError>` lacks it too. The cause would
//   name the box, and a `help` could ask for an impl that the program has already.
// Handled: the cause names the type that has to change, with what holds for that one. Where the
//   impl fails for another reason, there is no cause. Below a raiser, the type stays whole, since
//   another raiser can take it.
#[test]
fn the_type_inside_a_wrapper_is_the_cause() {
    let cx = TestFactCx {
        unmet: vec![("Boxed", Some("Mute")), ("Copied", None)],
        local: vec!["Mute"],
        ..TestFactCx::default()
    };
    let found = cx.source_cause(kind("Boxed"), None, Named("App"));
    let fix = ErrorKindFix {
        local: true,
        ..ErrorKindFix::default()
    };
    assert_eq!(found, no_kind("Mute", fix));
    assert_eq!(cx.source_cause(kind("Copied"), None, Named("App")), None);
    for whole in ["Boxed", "Copied"] {
        assert_eq!(cause(&cx, whole), no_kind(whole, ErrorKindFix::default()));
    }
}

// Concern: below a raiser, a `help` could ask for an impl on a type of the program that has one
//   already, whose bound fails. The two impls would conflict.
// Handled: the program counts as able to write the impl only where none is there.
#[test]
fn an_impl_with_an_unmet_bound_rules_another_one_out() {
    let cx = TestFactCx {
        unmet: vec![("Traced", Some("Mute")), ("Copied", None)],
        local: vec!["Traced", "Copied", "Mute"],
        ..TestFactCx::default()
    };
    for (source, local) in [("Traced", false), ("Copied", false), ("Mute", true)] {
        let fix = ErrorKindFix {
            local,
            ..ErrorKindFix::default()
        };
        assert_eq!(cause(&cx, source), no_kind(source, fix), "`{source}`");
    }
}
