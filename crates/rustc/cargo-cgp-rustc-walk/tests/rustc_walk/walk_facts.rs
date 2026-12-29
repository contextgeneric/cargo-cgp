//! What the compiler's context answers to the questions that the walk alone asks.

use cargo_cgp_walk::{
    CanBuildNodeKey as _, CanCompareObligations as _, CanEraseLifetimes as _,
    CanFindFieldRead as _, CanFingerprint as _, CanMeasureObligation as _, CanReadTypeHead as _,
    CanRecognizeFieldAccess as _, CanRecognizeFieldHolder as _, CanRecognizeOpenType as _,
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

// Property: the read behind a change of a field is on the same type with the same tag, and no other
//   requirement has one, a trait of the same name that the program declares included.
#[test]
fn a_change_of_a_field_leads_to_its_read() {
    let items = "pub mod own { pub trait HasFieldMut<Tag> {} } pub struct App; pub struct Name;";
    with_subject(items, "Subject = (App, Name)", |cx, pair, _| {
        let types = pair.tuple_fields();
        let on = |trait_did| -> ty::PolyTraitClause<'_> {
            let bound = ty::TraitRef::new(cx.tcx, trait_did, [types[0], types[1]]);
            ty::Binder::dummy(bound).upcast(cx.tcx)
        };
        let named = |name: &str, local: bool| {
            let mut traits = cx.tcx.all_traits_including_private();
            let found = traits.find(|&trait_did| {
                trait_did.is_local() == local && cx.tcx.item_name(trait_did).as_str() == name
            });
            on(found.expect("the trait is there"))
        };
        let read = named("HasField", false);
        assert_eq!(cx.field_read(named("HasFieldMut", false)), Some(read));
        assert_eq!(cx.field_read(named("HasFieldMut", true)), None);
        assert_eq!(cx.field_read(read), None);
    });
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

// Property: a struct can have a field, also one of another crate and one behind a reference, and no
//   type of another kind can.
#[test]
fn a_struct_alone_can_have_a_field() {
    let items = "pub struct Wrap<T>(pub T); pub struct Unit; pub enum Kind { A }\n\
                 #[derive(Clone, Copy)] pub union Both { a: u8, b: i8 }";
    for (ty, expected) in [
        ("Wrap<u8>", true),
        ("Unit", true),
        ("Vec<u8>", true),
        ("&'static &'static Unit", true),
        ("Kind", false),
        ("Both", false),
        ("&'static Kind", false),
        ("u8", false),
        ("(Unit, Unit)", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.can_have_fields(subject), expected, "{ty}");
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

// Property: a requirement holds an earlier one when parts of it can be left out so that the earlier
//   one remains, with each part in its place. It holds itself. A part that is lost, swapped, or
//   another one is not held, however much is added elsewhere.
// Concern: a chain that uses up a list grows in its other part, which must not count as growth.
// Handled: each argument has to hold the earlier one in its place, and a shorter list does not.
#[test]
fn a_requirement_holds_what_it_grew_out_of() {
    let items = "pub trait IsShown<T> {} pub struct Own; pub struct Two<A, B>(pub A, pub B);\n\
                 pub trait Asks<T> {}";
    for (earlier, later, expected) in [
        ("u8", "u8", true),
        ("u8", "u16", false),
        ("u8", "Vec<u8>", true),
        ("Vec<u8>", "u8", false),
        ("Vec<u8>", "Vec<Option<u8>>", true),
        ("Vec<u8>", "Option<Vec<u8>>", true),
        ("Vec<u8>", "Option<u8>", false),
        ("(u8, u16)", "(Vec<u8>, u16)", true),
        ("(u8, u16)", "(u16, Vec<u8>)", false),
        ("(u8, u16)", "(u16, Vec<(Option<u8>, u16)>)", true),
        ("(u8, u8)", "(u8, u8, u8)", false),
        ("Two<Own, u8>", "Two<Two<Own, u8>, u8>", true),
        ("Two<Own, u8>", "(Own, u8)", false),
        // The list gets shorter while the state grows.
        (
            "Two<Two<u8, Two<u8, Own>>, ()>",
            "Two<Two<u8, Own>, (u8, (u8, ()))>",
            false,
        ),
        ("&'static u8", "&'static Vec<u8>", true),
        ("&'static u8", "&'static mut u8", false),
        ("*const u8", "*const Vec<u8>", true),
        ("*const u8", "*mut u8", false),
        ("[u8; 4]", "[Vec<u8>; 4]", true),
        ("[u8; 4]", "[u8; 5]", false),
        ("&'static [u8]", "&'static [Option<u8>]", true),
        ("fn(u8) -> u16", "fn(Vec<u8>) -> Option<u16>", true),
        ("fn(u8) -> u16", "fn(u16) -> u8", false),
        ("Box<dyn Asks<u8>>", "Box<dyn Asks<Vec<u8>>>", false),
        ("Box<dyn Asks<u8>>", "Vec<Box<dyn Asks<u8>>>", true),
        ("u8", "Box<dyn Asks<u8>>", true),
    ] {
        let alias = format!("Subject = ({earlier}, {later})");
        with_subject(items, &alias, |cx, pair, _| {
            let types = pair.tuple_fields();
            let asked = |ty| clause(cx, "IsShown", &[cx.tcx.types.u8, ty]);
            let found = cx.is_held_in(asked(types[0]), asked(types[1]));
            assert_eq!(found, expected, "`{earlier}` in `{later}`");
        });
    }
}

// Property: the type that a requirement is on counts as its arguments do, and two requirements of
//   different traits hold nothing of each other.
#[test]
fn a_requirement_is_compared_with_its_own_type() {
    let items = "pub trait IsShown<T> {} pub trait IsSent<T> {}";
    with_subject(items, "Subject = Vec<u8>", |cx, vec, _| {
        let u8 = cx.tcx.types.u8;
        let small = clause(cx, "IsShown", &[u8, u8]);
        assert!(cx.is_held_in(small, clause(cx, "IsShown", &[vec, u8])));
        assert!(!cx.is_held_in(
            clause(cx, "IsShown", &[vec, u8]),
            clause(cx, "IsShown", &[u8, vec])
        ));
        assert!(!cx.is_held_in(small, clause(cx, "IsSent", &[u8, u8])));
    });
}

// Concern: comparing each part with each other one would take forever on a type that doubles.
// Handled: each pair of distinct parts is compared once.
// Property: a type of a hundred doublings is held in the next one, and not the other way round.
#[test]
fn types_that_double_are_compared() {
    with_subject("pub trait IsShown {}", "Subject = u8", |cx, ty, _| {
        let double = |ty| Ty::new_tup(cx.tcx, &[ty, ty]);
        let small = (0..100).fold(ty, |ty, _| double(ty));
        let (small, large) = [small, double(small)]
            .map(|ty| clause(cx, "IsShown", &[ty]))
            .into();
        assert!(cx.is_held_in(small, large));
        assert!(!cx.is_held_in(large, small));
    });
}
