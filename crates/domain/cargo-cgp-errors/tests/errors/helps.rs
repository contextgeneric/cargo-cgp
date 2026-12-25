//! The `help`s of the causes in a source error.

use cargo_cgp_errors::{ErrorKindFix, ErrorRoute, FormatTrait, SourceWithoutErrorKind};

use super::support::{
    Leaf, app_cause, dependency_tree_leaf, fix_help_messages, helps_of_two_routes,
};

fn source_without_kind(
    source: &str,
    local: bool,
    format: Option<FormatTrait>,
    route: Option<ErrorRoute>,
) -> Leaf {
    Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind {
        source: source.to_owned(),
        context: "App".to_owned(),
        fix: ErrorKindFix {
            local,
            format,
            route,
        },
    })
}

fn bare_key() -> Option<ErrorRoute> {
    Some(ErrorRoute::BareKey {
        component: "ErrorRaiserComponent".to_owned(),
        provider: "RaiseAnyhowError".to_owned(),
    })
}

fn open() -> Option<ErrorRoute> {
    Some(ErrorRoute::Redirect {
        path: "@ErrorRaiserComponent".to_owned(),
    })
}

// Property: a source error without an error kind gets the `CGP-E132` lead, the impl `help` only
//   for a type the program owns, and a route `help` in the form of the context's wiring only when
//   a formatting trait holds; the route `help` opens with "or" after the impl `help` (the
//   error-code catalog's `CGP-E132`).
#[test]
fn a_source_without_an_error_kind_names_the_impl_and_the_route_its_wiring_takes() {
    let local_bare = source_without_kind("ConfigError", true, Some(FormatTrait::Debug), bare_key());
    assert_eq!(
        dependency_tree_leaf(&local_bare),
        "[CGP-E132] `ConfigError` has no error kind: it does not implement `core::error::Error`"
    );
    assert_eq!(
        fix_help_messages(&[app_cause(local_bare)]),
        vec![
            "implement `core::error::Error` for `ConfigError`".to_owned(),
            "or replace `ErrorRaiserComponent: RaiseAnyhowError` with `open ErrorRaiserComponent;` \
             and one entry for each source type the context raises, with `ConfigError`'s routed \
             to a raiser that formats it through `Debug`"
                .to_owned(),
        ]
    );
    let foreign_open = source_without_kind("String", false, Some(FormatTrait::Display), open());
    assert_eq!(
        fix_help_messages(&[app_cause(foreign_open)]),
        vec![
            "route `String` to a raiser that formats it through `Display`, with its entry \
             `@ErrorRaiserComponent.String`"
                .to_owned()
        ]
    );
    let redirected = source_without_kind(
        "ConfigError",
        false,
        Some(FormatTrait::Debug),
        Some(ErrorRoute::Redirect {
            path: "@app.errors".to_owned(),
        }),
    );
    assert_eq!(
        fix_help_messages(&[app_cause(redirected)]),
        vec![
            "route `ConfigError` to a raiser that formats it through `Debug`, with its entry \
             `@app.errors.ConfigError`"
                .to_owned()
        ],
        "a key redirected to a path of the program's own names the entry under that path"
    );
    let unrouted = source_without_kind("ConfigError", true, Some(FormatTrait::Debug), None);
    assert_eq!(
        fix_help_messages(&[app_cause(unrouted)]),
        vec!["implement `core::error::Error` for `ConfigError`".to_owned()]
    );
    let unformatted = source_without_kind("Opaque", false, None, bare_key());
    assert!(fix_help_messages(&[app_cause(unformatted)]).is_empty());
}

// Concern: a source holding an erased lifetime would give an entry the reader cannot paste.
// Handled: the route `help` is left out for a source that is no typeable key.
#[test]
fn a_source_with_an_erased_lifetime_gets_no_route_help() {
    let borrowed = source_without_kind("&'_ str", false, Some(FormatTrait::Display), open());
    assert!(fix_help_messages(&[app_cause(borrowed)]).is_empty());
}

// Property: one source reached by two routes keeps a route `help` only when both routes read the
//   same wiring form, and the impl `help` only when both find the type local.
#[test]
fn a_source_without_an_error_kind_keeps_only_the_fixes_every_route_agrees_on() {
    let helps = helps_of_two_routes([
        source_without_kind("ConfigError", true, Some(FormatTrait::Debug), bare_key()),
        source_without_kind("ConfigError", true, Some(FormatTrait::Debug), open()),
    ]);
    assert_eq!(
        helps,
        vec!["implement `core::error::Error` for `ConfigError`".to_owned()]
    );
    let helps = helps_of_two_routes([
        source_without_kind("ConfigError", true, None, None),
        source_without_kind("ConfigError", false, None, None),
    ]);
    assert!(
        helps.is_empty(),
        "routes that disagree on the type's crate drop the impl help"
    );
}
