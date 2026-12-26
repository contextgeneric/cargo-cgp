//! The questions on two conflicting impls, answered by the compiler's context.
//!
//! The harness compiles each source, so no two impls of one conflict here. The tests ask about
//! keys of different tables.

use cargo_cgp_facts::{CanDescribeKeyByOwnName as _, CanListWiringEntries as _};
use cargo_cgp_rustc_handle::byte_range;
use cargo_cgp_wiring_conflicts::{
    CanCompareKeys as _, CanCompareMacroCalls as _, CanDescribeNamespace as _,
    CanRecognizeImplOverlap as _, CanRecognizeProviderMarker as _, ConflictSide,
};
use cargo_cgp_wiring_key::WiringKey;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_span::def_id::DefId;

use crate::rustc_wiring_conflicts::support::{ReaderCx, trait_named, with_subject};

// Property: only CGP's own `IsProviderFor` is the marker, and not a trait of the program with that
//   name.
#[test]
fn a_trait_of_the_name_alone_is_no_provider_marker() {
    let items = "pub mod own { pub trait IsProviderFor {} }\n\
                 pub struct App;\n\
                 impl own::IsProviderFor for App {}\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 #[cgp_impl(new GreetHello)]\n\
                 impl Greeter { fn greet(&self) {} }";
    with_subject(items, "Subject = App", |cx, _, _| {
        let named: Vec<DefId> = cx
            .tcx
            .all_traits_including_private()
            .filter(|&did| cx.tcx.item_name(did).as_str() == "IsProviderFor")
            .collect();
        assert_eq!(named.len(), 2, "CGP's trait and the program's");
        for did in named {
            assert_eq!(cx.is_provider_marker(did), !did.is_local());
        }
        assert!(!cx.is_provider_marker(trait_named(cx.tcx, "Greeter")));
    });
}

// Property: a namespace reads by its trait, with the arguments that come before the table and
//   without the table.
#[test]
fn a_namespace_reads_as_a_program_names_it() {
    let items = "cgp_namespace! { new ShopNs { String: Any } }\n\
                 #[cgp_component(Shower)]\n\
                 pub trait CanShow<Item> { fn show(&self, item: Item); }\n\
                 pub struct Any;\n\
                 #[cgp_impl(new ShowText)]\n\
                 #[default_impl(String in DefaultImpls1<ShowerComponent>)]\n\
                 impl Shower<String> { fn show(&self, _item: String) {} }";
    let items = format!("use cgp::core::component::DefaultImpls1;\n{items}");
    with_subject(&items, "Subject = Any", |cx, _, _| {
        // A test's compilation shortens no path, so the marker prints with its whole path without
        // the wrapper here.
        for (name, expected) in [
            ("ShopNs", "ShopNs"),
            ("DefaultImpls1", "DefaultImpls1<ShowerComponent>"),
        ] {
            let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
            let own = impls.find(|did| did.is_local()).expect("the entry");
            assert_eq!(
                with_forced_trimmed_paths!(cx.describe_namespace(own)),
                expected
            );
        }
    });
}

// Property: two impls overlap exactly when they are of one trait and some choice of their
//   parameters gives them one type and the same arguments, whichever is asked first. A parameter
//   stands for one type wherever it is written.
// Sample: a bound keeps the impls of `Holder` apart, which their headers do not show.
#[test]
fn two_impls_overlap_by_their_headers() {
    let items = "pub struct App<T, U = T>(pub T, pub U);\n\
                 pub struct Lent<'a>(pub &'a u8);\n\
                 pub struct Grid<const N: usize>;\n\
                 pub trait One<T> {}\n\
                 pub trait Two<T> {}\n\
                 pub trait Three<T> {}\n\
                 pub trait Bounded {}\n\
                 pub trait Never {}\n\
                 pub trait Holder<T> {}\n\
                 impl One<u8> for App<u8> {}\n\
                 impl One<u16> for App<u8> {}\n\
                 impl<T> Two<T> for App<T> {}\n\
                 impl Three<u8> for App<u16> {}\n\
                 impl<T> Three<T> for App<T, u8> {}\n\
                 impl<'a> One<u8> for Lent<'a> {}\n\
                 impl One<u8> for Grid<1> {}\n\
                 impl One<u8> for Grid<2> {}\n\
                 impl<const N: usize> Two<u8> for Grid<N> {}\n\
                 impl<T: Never> Holder<T> for T {}\n\
                 impl<T> Holder<T> for Vec<T> {}\n\
                 impl Holder<u8> for u8 {}";
    with_subject(items, "Subject = App<u8>", |cx, _, _| {
        let header = |did: DefId| {
            let of = cx.tcx.impl_trait_ref(did).skip_binder();
            with_forced_trimmed_paths!(of.to_string())
        };
        let local = |name: &str| {
            let impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
            impls.filter(|did| did.is_local()).collect::<Vec<DefId>>()
        };
        let impls = ["One", "Two", "Three", "Holder"].map(local).concat();
        let mut overlapping = Vec::new();
        for (place, &one) in impls.iter().enumerate() {
            assert!(cx.do_impls_overlap(one, one), "`{}`", header(one));
            for &other in &impls[place + 1..] {
                let found = cx.do_impls_overlap(one, other);
                assert_eq!(cx.do_impls_overlap(other, one), found);
                if found {
                    overlapping.push((header(one), header(other)));
                }
            }
        }
        // `T` in `Holder<T> for T` is `u8` for the last impl, and nothing is a `Vec` of itself.
        let expected = ("<T as Holder<T>>", "<u8 as Holder<u8>>");
        let expected = vec![(expected.0.to_owned(), expected.1.to_owned())];
        assert_eq!(overlapping, expected);
    });
}

// Property: an impl is of the call of a place exactly when one call of a macro of the program wrote
//   both, or the program wrote both itself. So the places of two impls that one macro writes tell
//   the calls apart, although their bytes are the same, for the impls of an entry, of a namespace,
//   and by hand.
#[test]
fn an_impl_is_of_the_call_that_wrote_it() {
    let items = "pub struct Any;\n\
                 pub struct App;\n\
                 pub struct Shop;\n\
                 pub trait Plain {}\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 cgp_namespace! { new AppNs {} }\n\
                 cgp_namespace! { new ShopNs {} }\n\
                 macro_rules! write { ($table:ident, $namespace:ident) => {\n\
                     delegate_components! { $table { GreeterComponent: Any } }\n\
                     cgp_namespace! { $namespace { GreeterComponent: Any } }\n\
                     impl Plain for $table {}\n\
                 } }\n\
                 write!(App, AppNs);\n\
                 write!(Shop, ShopNs);\n\
                 delegate_components! { App { String: Any } }\n\
                 impl Plain for Any {}";
    with_subject(items, "Subject = App", |cx, _, _| {
        let local = |name: &str| {
            let impls = cx.tcx.all_impls(trait_named(cx.tcx, name));
            impls.filter(|did| did.is_local()).collect::<Vec<DefId>>()
        };
        let named = |did: DefId| cx.tcx.impl_trait_ref(did).skip_binder().to_string();
        let groups = [
            local("DelegateComponent"),
            [local("AppNs"), local("ShopNs")].concat(),
            local("Plain"),
        ];
        let is_by_hand =
            |did: DefId| named(did).contains("String") || named(did).contains("Any as");
        for impls in groups {
            for &one in &impls {
                for &other in &impls {
                    let found = cx.is_of_same_call(one, cx.tcx.def_span(other));
                    assert_eq!(found, one == other, "{} at {}", named(one), named(other));
                }
            }
            let written = impls.iter().filter(|&&did| !is_by_hand(did));
            let places: Vec<_> = written
                .map(|&did| byte_range(cx.tcx.def_span(did)))
                .collect();
            assert!(places.len() == 2, "{places:?}");
        }
        let [by_hand, other] =
            [("Plain", "Any as"), ("DelegateComponent", "String")].map(|(name, part)| {
                let mut impls = local(name).into_iter();
                impls.find(|&did| named(did).contains(part)).expect(part)
            });
        assert!(cx.is_of_same_call(by_hand, cx.tcx.def_span(other)));
    });
}

/// The key that two entries share.
#[derive(Debug, PartialEq)]
enum Shared {
    /// They share none.
    Nothing,
    /// The key has no wording.
    Unworded,
    /// The key is this path.
    Path(&'static str),
}

/// Check the comparison of the keys `first` and `later`, each the key of the one entry of a table:
/// whether each covers the other, and the key that they share.
fn check_keys(first: &str, later: &str, covers: (bool, bool), expected: Shared) {
    let items = format!(
        "pub struct Any;\n\
         pub struct Eval;\n\
         pub struct Wrap<T>(pub T);\n\
         pub struct First;\n\
         pub struct Later;\n\
         delegate_components! {{ First {{ {first}: Any }} }}\n\
         delegate_components! {{ Later {{ {later}: Any }} }}"
    );
    with_subject(&items, "Subject = (First, Later)", |cx, tables, _| {
        let [first_side, later_side] = [0, 1].map(|place| {
            let entries = cx.wiring_entries(tables.tuple_fields()[place]);
            let [entry] = &entries[..] else {
                panic!("each table has one entry");
            };
            ConflictSide::<ReaderCx<'_>> {
                impl_did: entry.impl_did,
                key: entry.key,
            }
        });
        assert_eq!(
            (
                cx.covers_key(&first_side, &later_side),
                cx.covers_key(&later_side, &first_side),
            ),
            covers,
            "`{first}` and `{later}`: which covers the other"
        );
        let shared = cx.shared_key(&first_side, &later_side);
        let worded = shared.and_then(|key| cx.describe_key_by_own_name(key, later_side.impl_did));
        let (shares, path) = match expected {
            Shared::Nothing => (false, None),
            Shared::Unworded => (true, None),
            Shared::Path(path) => (true, Some(WiringKey::Path(path.to_owned()))),
        };
        assert_eq!(shared.is_some(), shares, "`{first}` and `{later}`: a key");
        assert_eq!(worded, path, "`{first}` and `{later}`: the key's wording");
    });
}

// Property: a key covers another exactly when it matches every key that the other does, and the key
//   that two share is the most general one that both match.
#[test]
fn two_keys_compare_by_what_they_match() {
    // One covers the other, in either order. The shared key is then the narrower one.
    let (wide, narrow) = ("@app.<T> Wrap<T>", "@app.Wrap<u64>");
    check_keys(wide, narrow, (true, false), Shared::Path("@app.Wrap<u64>"));
    check_keys(narrow, wide, (false, true), Shared::Path("@app.Wrap<u64>"));
    // A path covers the longer paths beneath it.
    check_keys(
        "@app",
        "@app.Eval",
        (true, false),
        Shared::Path("@app.Eval"),
    );
    // Neither covers the other, and they share a part.
    check_keys(
        "@app.Eval",
        "@app.<Code> Code.u64",
        (false, false),
        Shared::Path("@app.Eval.u64"),
    );
    // Each covers the other: they are one key, with names of its own in each entry.
    check_keys(
        "@app.<A> A.u8",
        "@app.<B> B.u8",
        (true, true),
        Shared::Path("@app.B.u8"),
    );
    // They share nothing.
    check_keys("@app.Eval", "@app.u64", (false, false), Shared::Nothing);
}

// Property: the shared key names a type parameter as the later entry does, and a part that only the
//   earlier entry leaves open reads as `_`, as an open const parameter does. Where that part is the
//   end of the earlier path, which is the longer one, the key has no wording.
#[test]
fn a_shared_key_is_written_as_the_later_entry_writes_it() {
    check_keys(
        "@app.<Code> Code.u64",
        "@app.Eval",
        (false, false),
        Shared::Unworded,
    );
    check_keys(
        "@app.<A> A.u8",
        "@app.<B> B",
        (false, true),
        Shared::Unworded,
    );
    check_keys(
        "@app.<T> Wrap<T>",
        "@app.<Item> Item",
        (false, true),
        Shared::Path("@app.Wrap<_>"),
    );
    check_keys(
        "@app.<const N: usize> [u8; N]",
        "@app.<const M: usize> [u8; M]",
        (true, true),
        Shared::Path("@app.[u8; _]"),
    );
}
