//! What the compiler's context answers about a source error, its raiser, and the entry that wires
//! the raiser.

use cargo_cgp_errors::{
    CanCheckFormat as _, CanFindTypeWithoutError as _, CanFindTypeWithoutKind as _,
    CanReadRaiser as _, CanReadRaiserEntry as _, FormatTrait, Raiser,
};
use cargo_cgp_facts::CanListWiringEntries as _;
use cargo_cgp_rustc_handle::RustcFactTypes;
use rustc_middle::ty;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_errors::support::{obligation, with_subject};

// Property: a source is the type that the bound on the kind is on, and a raiser the provider and
//   the context of its obligation. The lifetimes of the source and of the provider are erased.
#[test]
fn a_source_and_its_raiser_come_from_their_obligations() {
    let items = "pub struct Lent<'a>(pub &'a str);\n\
                 pub struct Raise<'a>(pub &'a str);\n\
                 pub struct App;";
    let alias = "Subject = (Lent<'static>, Raise<'static>, App)";
    with_subject(items, alias, |cx, tuple, _| {
        let [source, raiser, context] = tuple.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let bound = obligation(cx, "ErrorImplKind", &[source]);
        let raised = obligation(cx, "ErrorRaiser", &[raiser, context, source]);
        let erase = |ty| cx.tcx.erase_and_anonymize_regions(ty);
        assert_ne!(erase(source), source, "the source has a lifetime");
        assert_eq!(cx.type_without_kind(bound), Some(erase(source)));
        let expected = Raiser::<RustcFactTypes<'_>> {
            provider: erase(raiser),
            context,
        };
        assert_eq!(cx.raiser_of(raised), Some(expected));
        // Neither trait stands in for the other, and no other trait stands in for one of them.
        let wrapped = obligation(cx, "ErrorWrapper", &[raiser, context, source]);
        let clone = obligation(cx, "Clone", &[source]);
        for other in [raised, wrapped, clone] {
            assert_eq!(cx.type_without_kind(other), None, "{other:?}");
        }
        for other in [bound, wrapped, clone] {
            assert_eq!(cx.raiser_of(other), None, "{other:?}");
        }
    });
}

// Property: a trait of the program that has the name of one of the two is none.
#[test]
fn a_programs_own_trait_of_the_name_is_none() {
    let items = "pub trait ErrorImplKind {}\npub trait ErrorRaiser<Context, Source> {}";
    with_subject(items, "Subject = (u8, u16, u32)", |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let named = |name: &str, own: bool| {
            let mut traits = cx.tcx.all_traits_including_private();
            traits
                .find(|&found| found.is_local() == own && cx.tcx.item_name(found).as_str() == name)
                .expect("the trait exists")
        };
        let kind = |own| ty::TraitRef::new(cx.tcx, named("ErrorImplKind", own), [types[0]]);
        let raiser = |own| ty::TraitRef::new(cx.tcx, named("ErrorRaiser", own), types);
        assert!(cx.type_without_kind(kind(false)).is_some());
        assert_eq!(cx.type_without_kind(kind(true)), None);
        assert!(cx.raiser_of(raiser(false)).is_some());
        assert_eq!(cx.raiser_of(raiser(true)), None);
    });
}

// Property: a source is formatted by each trait that the impls implement for it, those that the
//   impl needs in turn included, whatever lifetime an impl asks for. A type parameter is not
//   formatted by either.
#[test]
fn a_source_is_formatted_by_the_impls() {
    let items = "use core::fmt;\n\
                 #[derive(Debug)]\n\
                 pub struct Dumped;\n\
                 pub struct Mute;\n\
                 pub struct Lent<'a>(pub &'a str);\n\
                 impl fmt::Display for Lent<'static> {\n\
                     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.0) }\n\
                 }";
    for (alias, display, debug) in [
        ("Subject = String", true, true),
        ("Subject = &'static str", true, true),
        ("Subject = Vec<u8>", false, true),
        ("Subject = Vec<Mute>", false, false),
        ("Subject = Dumped", false, true),
        ("Subject = Mute", false, false),
        ("Subject = Lent<'static>", true, false),
        ("Subject<T> = T", false, false),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            let ty = cx.tcx.erase_and_anonymize_regions(ty);
            let shown = cx.is_formatted_by(ty, FormatTrait::Display);
            assert_eq!(shown, display, "`{alias}` by `Display`");
            let dumped = cx.is_formatted_by(ty, FormatTrait::Debug);
            assert_eq!(dumped, debug, "`{alias}` by `Debug`");
        });
    }
}

// Property: the type without `Error` is the innermost one that the impls ask for the trait. It is
//   the type itself where no impl is there for it, and where the bound that fails is the one on a
//   size. There is none where an impl fails for another reason or for two, where the impls go on
//   without an end, and where the innermost type declares the kind of a type without the trait.
#[test]
fn the_innermost_type_lacks_the_error_impl() {
    let items = "use core::{error::Error, fmt};\n\
                 #[derive(Debug)]\n\
                 pub struct Mute;\n\
                 #[derive(Debug)]\n\
                 pub struct Traced<E>(pub E);\n\
                 impl<E> fmt::Display for Traced<E> {\n\
                     fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }\n\
                 }\n\
                 impl<E: Error> Error for Traced<E> {}\n\
                 #[derive(Debug)]\n\
                 pub struct Shown<T>(pub T);\n\
                 impl<T> fmt::Display for Shown<T> {\n\
                     fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }\n\
                 }\n\
                 impl<T: fmt::Debug + Copy> Error for Shown<T> {}\n\
                 #[derive(Debug)]\n\
                 pub struct Both<A, B>(pub A, pub B);\n\
                 impl<A, B> fmt::Display for Both<A, B> {\n\
                     fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }\n\
                 }\n\
                 impl<A: Error, B: Error> Error for Both<A, B> {}\n\
                 #[derive(Debug)]\n\
                 pub struct Deep<T>(pub T);\n\
                 impl<T> fmt::Display for Deep<T> {\n\
                     fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }\n\
                 }\n\
                 impl<T: fmt::Debug> Error for Deep<T> where Deep<Box<T>>: Error {}\n\
                 #[derive(Debug)]\n\
                 pub struct Tagged;\n\
                 impl cgp::core::base::traits::ErrorImplKind for Tagged {\n\
                     type Kind = cgp::core::base::types::IsUnimplemented;\n\
                 }";
    for (source, lacking) in [
        ("Mute", Some("Mute")),
        ("String", Some("String")),
        ("Vec<Mute>", Some("Vec<Mute>")),
        ("Box<dyn Error>", Some("Box<dyn Error>")),
        ("Traced<Mute>", Some("Mute")),
        ("Box<Mute>", Some("Mute")),
        ("&'static Mute", Some("Mute")),
        // The library rules the trait out for a `&str` itself, by a negative impl.
        ("&'static &'static str", Some("&str")),
        ("Traced<Box<Vec<Mute>>>", Some("Vec<Mute>")),
        ("Both<Mute, fmt::Error>", Some("Mute")),
        ("Both<Mute, String>", None),
        ("Shown<String>", None),
        ("Deep<u8>", None),
        ("Traced<Tagged>", None),
    ] {
        with_subject(items, &format!("Subject = {source}"), |cx, ty, _| {
            let ty = cx.tcx.erase_and_anonymize_regions(ty);
            let found = cx.type_without_error(ty);
            let shown = found.map(|ty| with_forced_trimmed_paths!(ty.to_string()));
            assert_eq!(shown.as_deref(), lacking, "`{source}`");
        });
    }
}

// Property: an entry of CGP's key gives what it maps the key to, without its lifetimes, whichever
//   form it has, with a parameter of a generic table. An entry of another key gives nothing, one of
//   the program's own key of the name and the join of a namespace included.
#[test]
fn only_an_entry_of_the_raisers_key_gives_a_raiser() {
    let items = "use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};\n\
                 use std::marker::PhantomData;\n\
                 pub mod own { pub struct ErrorRaiserComponent; }\n\
                 pub struct Raise<'a>(pub PhantomData<&'a str>);\n\
                 pub struct Bare;\n\
                 delegate_components! { Bare { ErrorRaiserComponent: Raise<'static> } }\n\
                 pub struct Kept<T>(pub T);\n\
                 pub struct Shop<T>(pub T);\n\
                 delegate_components! { <T> Shop<T> { ErrorRaiserComponent: Kept<T> } }\n\
                 pub struct Opened;\n\
                 delegate_components! { Opened { open ErrorRaiserComponent; } }\n\
                 pub struct Named;\n\
                 delegate_components! { Named { own::ErrorRaiserComponent: Raise<'static> } }\n\
                 pub struct Typed;\n\
                 delegate_components! { Typed { ErrorTypeProviderComponent: UseType<String> } }\n\
                 cgp_namespace! { new ShopNs { ErrorRaiserComponent => @app.raise } }\n\
                 pub struct Joined;\n\
                 delegate_components! { Joined { namespace ShopNs; } }";
    for (table, expected) in [
        ("Bare", Some("Raise<'_>")),
        ("Shop<u8>", Some("Kept<T>")),
        ("Opened", Some("RedirectLookup<")),
        ("Named", None),
        ("Typed", None),
        ("Joined", None),
    ] {
        with_subject(items, &format!("Subject = {table}"), |cx, ty, _| {
            let entries = cx.wiring_entries(ty);
            let [entry] = &entries[..] else {
                panic!("`{table}` has one entry: {entries:?}");
            };
            let found = cx.raiser_delegate(entry);
            let shown = found.map(|ty| with_forced_trimmed_paths!(ty.to_string()));
            assert_eq!(shown.is_some(), expected.is_some(), "on `{table}`");
            let starts = shown
                .unwrap_or_default()
                .starts_with(expected.unwrap_or(""));
            assert!(starts, "on `{table}`: {found:?}");
            if let Some(ty) = found {
                assert_eq!(cx.tcx.erase_and_anonymize_regions(ty), ty);
            }
        });
    }
}
