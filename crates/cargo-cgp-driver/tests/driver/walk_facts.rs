//! What the compiler's context answers to the questions that the walk alone asks.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_facts::CanReadTraitRef as _;
use cargo_cgp_walk::{
    CanBuildNodeKey as _, CanEraseLifetimes as _, CanFingerprint as _, CanReadMisdirectedImpl as _,
    CanRecognizeContext as _, CanRecognizeFieldAccess as _, CanRecognizeOpenType as _,
    CanRecognizeProviderCheck as _, CanRecognizeRedirectLookup as _, CanRecognizeTableLookup as _,
    CanRecognizeTypeError as _, CanRenderTrait as _,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty, Upcast as _};
use rustc_span::def_id::DefId;

use crate::driver::subject::{trait_named, with_subject};
use crate::driver::walked::{clause, unknown};

/// Check that `recognize` takes exactly those traits of CGP that `names` holds, among the traits of
/// its machinery and traits of the same names that the program declares.
fn check_recognized(names: &[&str], recognize: impl Fn(RustcCx<'_, '_>, DefId) -> bool + Sync) {
    let all = [
        "DelegateComponent",
        "CanUseComponent",
        "IsProviderFor",
        "HasField",
        "HasFieldMut",
        "HasFields",
    ];
    let own = all.map(|name| format!("pub trait {name} {{}}")).join(" ");
    with_subject(
        &format!("pub mod own {{ {own} }}"),
        "Subject = u8",
        |cx, _, _| {
            for name in all {
                let traits: Vec<_> = cx
                    .tcx
                    .all_traits_including_private()
                    .filter(|&trait_did| cx.tcx.item_name(trait_did).as_str() == name)
                    .collect();
                assert_eq!(traits.len(), 2, "`{name}` of CGP and of the program");
                for trait_did in traits {
                    let expected = !trait_did.is_local() && names.contains(&name);
                    assert_eq!(recognize(cx, trait_did), expected, "{trait_did:?}");
                }
            }
        },
    );
}

// Property: each part of the machinery is recognized by its definition, and no trait of the same
//   name is taken for it.
#[test]
fn a_trait_of_the_machinery_is_known_by_its_definition() {
    check_recognized(&["DelegateComponent"], |cx, trait_did| {
        cx.is_table_lookup(trait_did)
    });
    check_recognized(&["CanUseComponent", "IsProviderFor"], |cx, trait_did| {
        cx.is_provider_check(trait_did)
    });
    check_recognized(&["HasField"], |cx, trait_did| cx.is_field_access(trait_did));
}

// Property: two requirements that differ by a lifetime alone are equal once their lifetimes are
//   erased, and two of other types or of another trait are not.
#[test]
fn a_requirement_is_the_same_whatever_its_lifetimes() {
    let items = "pub trait IsLent {}\npub trait IsKept {}";
    let alias = "Subject<'a> = (&'a u8, &'static u8, &'static u16)";
    with_subject(items, alias, |cx, tuple, _| {
        let [bound, fixed, other] = tuple.tuple_fields()[..] else {
            panic!("the alias is a triple");
        };
        // `clause` erases the lifetimes itself.
        let asks = |name, ty| -> ty::PolyTraitClause<'_> {
            let bound = ty::TraitRef::new(cx.tcx, trait_named(cx.tcx, name), [ty]);
            ty::Binder::dummy(bound).upcast(cx.tcx)
        };
        assert_ne!(asks("IsLent", bound), asks("IsLent", fixed));
        let erased = |name, ty| cx.erase_lifetimes(asks(name, ty));
        assert_eq!(erased("IsLent", bound), erased("IsLent", fixed));
        assert_ne!(erased("IsLent", bound), erased("IsLent", other));
        assert_ne!(erased("IsLent", bound), erased("IsKept", bound));
    });
}

// Property: two requirements have the same fingerprint, and below one context the same key,
//   exactly when they are equal. Two types of one name are two types. The key differs for two
//   contexts, and the fingerprint knows none.
#[test]
fn what_stands_for_a_requirement_tells_it_from_others() {
    let items = "pub mod a { pub struct Coin; }\n\
                 pub mod b { pub struct Coin; }\n\
                 pub trait IsPriced {}\n\
                 pub trait IsSold {}";
    with_subject(items, "Subject = (a::Coin, b::Coin)", |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let nodes: Vec<_> = ["IsPriced", "IsSold"]
            .iter()
            .flat_map(|name| types.iter().map(|ty| clause(cx, name, &[ty])))
            .collect();
        for one in &nodes {
            for other in &nodes {
                let same = one == other;
                assert_eq!(cx.fingerprint(*one) == cx.fingerprint(*other), same);
                for (at, context) in types.iter().enumerate() {
                    let key = cx.node_key(*one, types[0]);
                    let same = same && at == 0;
                    assert_eq!(key == cx.node_key(*other, context), same, "{one} {other}");
                }
            }
        }
    });
}

// Property: a requirement holds an open type exactly when one stands in it, at any depth, as its
//   type or as an argument. An open type is no `{type error}`.
#[test]
fn an_open_type_is_found_at_any_depth() {
    with_subject("pub trait IsLent<T> {}", "Subject = u8", |cx, byte, _| {
        let open = unknown(cx.tcx);
        let pair = |first, second| Ty::new_tup(cx.tcx, &[first, second]);
        for (types, expected) in [
            ([byte, byte], false),
            ([open, byte], true),
            ([byte, open], true),
            ([byte, pair(byte, pair(open, byte))], true),
            ([pair(byte, byte), byte], false),
        ] {
            let node = clause(cx, "IsLent", &types);
            assert_eq!(cx.holds_open_type(node), expected, "{node}");
            assert!(!cx.holds_type_error(node), "{node}");
        }
    });
}

// Property: a struct, an enum, or a union of the program can be a context, with wiring or without,
//   and one of another crate can when some instance has wiring. A type without a definition cannot.
#[test]
fn a_type_can_be_a_context_by_its_definition_or_its_wiring() {
    let items = "pub struct App;\n\
                 pub enum Kind { One }\n\
                 pub union Bits { pub byte: u8 }\n\
                 pub struct KeyComponent;\n\
                 delegate_components! { Vec<u8> { KeyComponent: App } }";
    for (ty, expected) in [
        ("App", true),
        ("Kind", true),
        ("Bits", true),
        ("Vec<u8>", true),
        ("Vec<App>", true),
        ("Box<App>", false),
        ("&'static App", false),
        ("(App,)", false),
        ("u8", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.can_be_context(subject), expected, "`{ty}`");
        });
    }
}

/// `ShowPlain` names the consumer trait in its impl, as `#[cgp_impl]` writes such a header. So do
/// `ShowTwice`, by two impls, and `ShowOwn`, beside an impl of the provider trait. `ShowPart` takes
/// a type of its own, and `ShowByHand` calls its context by another name. The impl of `ShowOne` is
/// for one of its instances.
const MISDIRECTED: &str = "\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<T> { fn show(&self); }\n\
    pub trait IsPriced {}\n\
    pub trait IsSold<'a> {}\n\
    pub trait HasUnit { type Unit; }\n\
    pub struct App;\n\
    impl HasUnit for App { type Unit = u16; }\n\
    pub struct ShowPlain;\n\
    impl<'a, __Context__> CanShow<(&'a (), __Context__)> for ShowPlain\n\
    where __Context__: IsPriced + IsSold<'a> + HasUnit<Unit = u8> { fn show(&self) {} }\n\
    pub struct ShowRight;\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowRight\n\
    where __Context__: HasUnit<Unit = u16> { fn show(&self) {} }\n\
    pub struct ShowTwice;\n\
    impl<__Context__> CanShow<(__Context__,)> for ShowTwice { fn show(&self) {} }\n\
    impl<__Context__> CanShow<[__Context__; 1]> for ShowTwice { fn show(&self) {} }\n\
    pub struct ShowPart;\n\
    impl<__Context__, T> CanShow<(__Context__, T)> for ShowPart { fn show(&self) {} }\n\
    pub struct ShowByHand;\n\
    impl<C> CanShow<(u8, C)> for ShowByHand { fn show(&self) {} }\n\
    pub struct ShowOne<T>(pub T);\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowOne<u16> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowOwn)]\n\
    impl Shower<u8> { fn show(&self) {} }\n\
    impl<__Context__> CanShow<(u8, __Context__)> for ShowOwn { fn show(&self) {} }";

// Property: the impl of a provider that names the consumer trait gives its bounds for the context,
//   without their lifetimes, and the associated type that is another one. It does only for a
//   provider trait on a provider that serves another type, and that has exactly one such impl, for
//   its own arguments, and none of the provider trait.
#[test]
fn a_misdirected_impl_says_what_its_provider_needs() {
    let plain = [
        "App: HasUnit",
        "App: IsPriced",
        "App: IsSold<'_>",
        "App: Sized",
    ];
    let right = ["App: HasUnit", "App: Sized"];
    let one = ["App: Sized"];
    for (name, types, bounds, unit) in [
        ("Shower", "ShowPlain, App, u8", Some(&plain[..]), Some("u8")),
        ("Shower", "ShowRight, App, u8", Some(&right[..]), None),
        ("CanShow", "ShowPlain, u8", None, None),
        ("Shower", "ShowPlain, ShowPlain, u8", None, None),
        ("Shower", "ShowTwice, App, u8", None, None),
        ("Shower", "ShowPart, App, u8", None, None),
        ("Shower", "ShowByHand, App, u8", None, None),
        ("Shower", "ShowOwn, App, u8", None, None),
        ("Shower", "ShowOne<u16>, App, u8", Some(&one[..]), None),
        ("Shower", "ShowOne<u8>, App, u8", None, None),
        ("Shower", "App, App, u8", None, None),
        ("Shower", "Vec<u8>, App, u8", None, None),
    ] {
        with_subject(
            MISDIRECTED,
            &format!("Subject = ({types},)"),
            |cx, tuple, _| {
                let node = clause(cx, name, tuple.tuple_fields());
                let found = cx.misdirected_obligations(node).map(|found| {
                    let print = |bound| with_forced_trimmed_paths!(format!("{bound}"));
                    found.into_iter().map(print).collect::<Vec<_>>()
                });
                let bounds = bounds.map(|bounds| bounds.iter().map(|b| b.to_string()).collect());
                assert_eq!(found, bounds, "`{name}` of `{types}`");
                let found = cx.misdirected_mismatch(node);
                let found = found.map(|found| found.expected.to_string());
                assert_eq!(found.as_deref(), unit, "`{name}` of `{types}`");
            },
        );
    }
}

// Property: exactly the `RedirectLookup` of CGP looks an entry up along a path.
#[test]
fn only_the_redirect_lookup_of_cgp_follows_a_path() {
    let items = "use cgp::core::component::RedirectLookup;\n\
                 pub mod own { pub struct RedirectLookup<A, B>(pub A, pub B); }\n\
                 pub struct App;\n\
                 pub type Route = Path!(@shop);";
    for (ty, expected) in [
        ("RedirectLookup<App, Route>", true),
        ("own::RedirectLookup<App, Route>", false),
        ("&'static RedirectLookup<App, Route>", false),
        ("App", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, ty, _| {
            assert_eq!(cx.is_redirect_lookup(ty), expected, "`{ty}`");
        });
    }
}

// Property: a trait reads as its name with the arguments after the skipped types. A lifetime is not
//   skipped, wherever the types start, and a list of types reads as its macro.
#[test]
fn a_trait_reads_with_the_arguments_that_are_not_skipped() {
    let items = "pub trait CanLend<'a, C, T> {}\npub trait CanGreet {}\npub struct App;";
    let subject = "Subject = (App, App, Product![u8])";
    with_subject(items, subject, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        for (name, count, skip, expected) in [
            ("CanLend", 3, 0, "CanLend<App, '_, App, Product![u8]>"),
            ("CanLend", 3, 1, "CanLend<'_, App, Product![u8]>"),
            ("CanLend", 3, 2, "CanLend<'_, Product![u8]>"),
            ("CanLend", 3, 3, "CanLend<'_>"),
            ("CanGreet", 1, 1, "CanGreet"),
            ("CanGreet", 1, 2, "CanGreet"),
        ] {
            let bound = cx.trait_ref_of(clause(cx, name, &types[..count]));
            let found = with_forced_trimmed_paths!(cx.render_trait(bound, skip));
            assert_eq!(found, expected, "`{name}` after {skip} types");
        }
    });
}
