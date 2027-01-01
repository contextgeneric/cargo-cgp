//! The cause of a source error without an error kind, and the route that its raiser takes, over the
//! wiring that the compiler collected.

use cargo_cgp_errors::{ErrorKindFix, ErrorRoute, FormatTrait, SourceWithoutErrorKind};
use cargo_cgp_leaf::Leaf;

use crate::rustc_context::causes::{Unmet, cause_of};

/// `Raise` is a raiser. Each context wires the raiser's component in another way: `Bare` by its
/// key, `Opened` by `open`, `Pathed` along a path, `Bundled` to a table that holds the raiser, and
/// `Joined` by a namespace alone. `Unwired` has an entry for another component, and one for a type.
/// `Shown` and `Dumped` each implement one formatting trait, and `Mute` neither.
const SHOP: &str = "use core::fmt;\n\
                    use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};\n\
                    use cgp::core::base::traits::ErrorImplKind;\n\
                    pub struct Mute;\n\
                    #[derive(Debug)]\n\
                    pub struct Dumped;\n\
                    pub struct Shown;\n\
                    impl fmt::Display for Shown {\n\
                        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(\"shown\") }\n\
                    }\n\
                    #[cgp_impl(new Raise)]\n\
                    #[use_type(HasErrorType.{Error = String})]\n\
                    impl<Source: ErrorImplKind> ErrorRaiser<Source> {\n\
                        fn raise_error(_source: Source) -> String { String::new() }\n\
                    }\n\
                    delegate_components! { new Table { ErrorRaiserComponent: Raise } }\n\
                    cgp_namespace! { new ShopNs { ErrorRaiserComponent => @app.raise } }\n\
                    pub struct Bare;\n\
                    delegate_components! { Bare { ErrorRaiserComponent: Raise } }\n\
                    pub struct Opened;\n\
                    delegate_components! { Opened { open ErrorRaiserComponent; @ErrorRaiserComponent.Mute: Raise } }\n\
                    pub struct Pathed;\n\
                    delegate_components! { Pathed { ErrorRaiserComponent => @app.errors, @app.errors.Mute: Raise } }\n\
                    pub struct Bundled;\n\
                    delegate_components! { Bundled { ErrorRaiserComponent: Table } }\n\
                    pub struct Joined;\n\
                    delegate_components! { Joined { namespace ShopNs; @app.raise: Raise } }\n\
                    pub struct Unwired;\n\
                    delegate_components! { Unwired { ErrorTypeProviderComponent: UseType<String>, u8: Raise } }\n\
                    pub mod own { pub struct ErrorRaiserComponent; }\n\
                    pub struct Named;\n\
                    delegate_components! { Named { own::ErrorRaiserComponent: Raise } }";

/// The cause of the source `source` that `Raise` raises on `context`.
fn raised(source: &str, context: &str) -> Option<Leaf> {
    let types = format!("Raise, {context}, {source}");
    let unmet = Unmet::bound("ErrorImplKind", source).below("ErrorRaiser", &types);
    cause_of(SHOP, Unmet { context, ..unmet })
}

/// The cause that `source` has no error kind on `context`, with its fix.
fn no_kind(source: &str, context: &str, fix: ErrorKindFix) -> Option<Leaf> {
    Some(Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind {
        source: source.to_owned(),
        context: context.to_owned(),
        fix,
    }))
}

// Property: the fix says whether the crate owns the source and which trait formats it, `Display`
//   before `Debug`. The solver confirms each.
#[test]
fn a_source_is_formatted_by_what_it_implements() {
    for (source, local, format) in [
        ("Mute", true, None),
        ("Dumped", true, Some(FormatTrait::Debug)),
        ("Shown", true, Some(FormatTrait::Display)),
        ("String", false, Some(FormatTrait::Display)),
        ("Vec<u8>", false, Some(FormatTrait::Debug)),
        ("Vec<Mute>", false, None),
    ] {
        let fix = ErrorKindFix {
            local,
            format,
            route: None,
        };
        assert_eq!(raised(source, "Unwired"), no_kind(source, "Unwired", fix));
    }
}

/// Check the route of the raiser on `context`.
fn check_route(context: &str, route: Option<ErrorRoute>) {
    let fix = ErrorKindFix {
        local: true,
        format: None,
        route,
    };
    assert_eq!(raised("Mute", context), no_kind("Mute", context, fix));
}

// Property: the route is the key that is wired to the raiser, or the path that the key's entry
//   reads.
#[test]
fn an_entry_of_the_context_gives_the_route() {
    let bare = ErrorRoute::BareKey {
        component: "ErrorRaiserComponent".to_owned(),
        provider: "Raise".to_owned(),
    };
    check_route("Bare", Some(bare));
    for (context, path) in [
        ("Opened", "@ErrorRaiserComponent"),
        ("Pathed", "@app.errors"),
    ] {
        let path = path.to_owned();
        check_route(context, Some(ErrorRoute::Redirect { path }));
    }
}

// Property: no route is given where the entry names another provider than the raiser, where a
//   namespace routes the raiser, or where the context has no entry of the raiser's key, one of the
//   program's own key of that name included.
#[test]
fn another_wiring_gives_no_route() {
    for context in ["Bundled", "Joined", "Unwired", "Named"] {
        check_route(context, None);
    }
}

/// The bound that `Mute` implements `name`, in a failure on `Bare`.
fn on_mute(name: &'static str) -> Unmet<'static> {
    Unmet {
        context: "Bare",
        ..Unmet::bound(name, "Mute")
    }
}

// Property: an error kind that no raiser asks for is the cause too, without a route, although the
//   context wires a raiser.
#[test]
fn an_error_kind_is_the_cause_without_a_raiser() {
    let kind = on_mute("ErrorImplKind");
    let fix = ErrorKindFix {
        local: true,
        ..ErrorKindFix::default()
    };
    for unmet in [
        kind,
        kind.below("HasErrorType", "Unwired"),
        kind.below("ErrorWrapper", "Raise, Bare, Mute"),
    ] {
        assert_eq!(cause_of(SHOP, unmet), no_kind("Mute", "Bare", fix.clone()));
    }
}

// Property: without a raiser, the cause names the type in a `Box` that lacks `Error`. Below a
//   raiser, it names the whole source.
#[test]
fn a_boxed_error_is_named_by_the_type_in_it() {
    let boxed = Unmet {
        context: "Unwired",
        ..Unmet::bound("ErrorImplKind", "Box<Mute>")
    };
    let local = ErrorKindFix {
        local: true,
        ..ErrorKindFix::default()
    };
    assert_eq!(cause_of(SHOP, boxed), no_kind("Mute", "Unwired", local));
    let whole = no_kind("Box<Mute>", "Unwired", ErrorKindFix::default());
    assert_eq!(raised("Box<Mute>", "Unwired"), whole);
}

// Property: another bound that a raiser has is an ordinary one.
#[test]
fn another_bound_is_no_source_error() {
    let clone = on_mute("Clone").below("ErrorRaiser", "Raise, Bare, Mute");
    let found = cause_of(SHOP, clone);
    assert!(matches!(found, Some(Leaf::Bound(_))), "{found:?}");
}
