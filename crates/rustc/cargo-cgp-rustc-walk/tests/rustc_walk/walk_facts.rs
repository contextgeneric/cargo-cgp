//! What the compiler's context answers to the questions that the walk alone asks.

use cargo_cgp_walk::{
    CanBuildNodeKey as _, CanEraseLifetimes as _, CanFingerprint as _, CanMeasureObligation as _,
    CanReadTypeHead as _, CanRecognizeFieldAccess as _, CanRecognizeOpenType as _,
    CanRecognizeProviderCheck as _, CanRecognizeTableLookup as _, CanRecognizeTypeError as _,
};
use rustc_middle::ty::{self, Ty, Upcast as _};
use rustc_span::def_id::DefId;

use crate::rustc_walk::support::{ReaderCx, clause, trait_named, unknown, with_subject};

/// Check that `recognize` takes exactly those traits of CGP that `names` holds, among the traits of
/// its machinery and traits of the same names that the program declares.
fn check_recognized(names: &[&str], recognize: impl Fn(ReaderCx<'_>, DefId) -> bool + Sync) {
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

// Property: the head of a type is the struct, the enum, or the union that it is an instance of,
//   whatever its arguments are, and no other type has one.
#[test]
fn the_head_of_a_type_is_its_definition() {
    let items = "pub struct Wrap<T>(pub T); pub enum Either<A, B> { Left(A), Right(B) }";
    for (alias, expected) in [
        ("Subject = Wrap<u8>", Some("Wrap")),
        ("Subject = Wrap<Wrap<(u8, u8)>>", Some("Wrap")),
        ("Subject = Either<Wrap<u8>, u8>", Some("Either")),
        ("Subject = u8", None),
        ("Subject = (Wrap<u8>, u8)", None),
        ("Subject = &'static Wrap<u8>", None),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            let head = cx.type_head(ty).map(|head| cx.tcx.item_name(head));
            let head = head.as_ref().map(|name| name.as_str());
            assert_eq!(head, expected, "{alias}");
        });
    }
}

// Property: the size of a requirement counts its type and each argument by all their parts, a part
//   that occurs twice as two, and the length of an array as a constant with its type.
#[test]
fn the_size_of_a_requirement_counts_every_part() {
    for (alias, expected) in [
        ("Subject = u8", 1),
        ("Subject = Vec<u8>", 3),
        ("Subject = (u8, u8)", 3),
        ("Subject = ((u8, u8), (u8, u8))", 7),
        ("Subject = [u8; 4]", 4),
        ("Subject = &'static u8", 2),
    ] {
        with_subject("pub trait IsShown<T> {}", alias, |cx, ty, _| {
            let alone = clause(cx, "IsShown", &[cx.tcx.types.u8, cx.tcx.types.u8]);
            assert_eq!(cx.written_size(alone), 2);
            let size = cx.written_size(clause(cx, "IsShown", &[cx.tcx.types.u8, ty]));
            assert_eq!(size, 1 + expected, "{alias}");
        });
    }
}

// Concern: a type that doubles at each of a hundred steps has more parts than a `usize` can count,
//   and counting them one by one would never end.
// Handled: the size of each distinct type is worked out once, and the sum stops at the largest
//   number.
// Property: for all n, a type that holds itself twice n times over has 2^(n + 1) - 1 parts, or the
//   largest number where that is larger.
#[test]
fn the_size_of_a_type_that_doubles_is_known() {
    with_subject("pub trait IsShown {}", "Subject = u8", |cx, ty, _| {
        let mut ty = ty;
        for step in 0..100 {
            let size = cx.written_size(clause(cx, "IsShown", &[ty]));
            let parts = 1_usize
                .checked_shl(step + 1)
                .map_or(usize::MAX, |double| double - 1);
            assert_eq!(size, parts, "after {step} steps");
            ty = Ty::new_tup(cx.tcx, &[ty, ty]);
        }
    });
}
