//! Tests for the decision on an impl that overlaps a `#[cgp_auto_dispatch]` trait's blanket impl,
//! over a program given as a list.

use cargo_cgp_dispatch_overlaps::{
    AutoDispatchOverlap, ClassifyAutoDispatchOverlap as _, NamedConflict, OverlapTarget,
};

use crate::dispatch_overlaps::overlap_cx::{BLANKET, OverlapCx, PlacedImpl, written};

/// What is reported for a conflict of `impls`, with the carets `carets`, whose messages give the
/// type `conflict`.
fn reported_as(
    impls: &[PlacedImpl],
    carets: &[u32],
    conflict: NamedConflict<'_>,
) -> Option<AutoDispatchOverlap> {
    let program = OverlapCx {
        impls: impls.to_vec(),
    };
    program.classify_auto_dispatch_overlap(carets, conflict)
}

/// What is reported for a conflict of `impls`, with the carets `carets`, whose messages give no
/// type.
fn reported(impls: &[PlacedImpl], carets: &[u32]) -> Option<AutoDispatchOverlap> {
    reported_as(impls, carets, NamedConflict::default())
}

/// The overlap of the program's impl of `HasArea` for `self_ty`, which is `target`.
fn overlap(self_ty: &str, target: OverlapTarget) -> Option<AutoDispatchOverlap> {
    Some(AutoDispatchOverlap {
        trait_name: "HasArea".to_owned(),
        self_ty: format!("printed {self_ty}"),
        target,
    })
}

// Property: the target follows from the type of the program's impl. It is `Nil`, else a type of the
//   program's crate, else one of another crate. A type that no crate defines is built in, and an
//   impl for a type parameter is left.
// Concern: a type of the program that is named `Nil` could read as CGP's.
// Handled: the type is asked for, and not its name.
#[test]
fn the_target_follows_from_the_type_of_the_impl() {
    for (self_ty, expected) in [
        ("cgp::Nil", overlap("Nil", OverlapTarget::Nil)),
        ("shop::Nil", overlap("Nil", OverlapTarget::Extensible)),
        ("shop::Shape", overlap("Shape", OverlapTarget::Extensible)),
        ("std::String", overlap("String", OverlapTarget::Foreign)),
        ("f64", overlap("f64", OverlapTarget::BuiltIn)),
        ("T", None),
    ] {
        let program = [BLANKET, written(self_ty)];
        assert_eq!(reported(&program, &[10, 20]), expected, "`{self_ty}`");
    }
}

// Property: the messages decide on an associated type alone. It is taken for the type that they
//   give, which another crate may make extensible when they say so, and which the program defines
//   otherwise. Without a type in them, the impl is left.
#[test]
fn the_messages_give_the_type_behind_an_associated_one() {
    let conflict = |self_ty, is_open| NamedConflict {
        trait_name: None,
        self_ty,
        is_open,
    };
    let named = |self_ty: &str, target| {
        Some(AutoDispatchOverlap {
            trait_name: "HasArea".to_owned(),
            self_ty: self_ty.to_owned(),
            target,
        })
    };
    let associated = [BLANKET, written("<App as HasShapeType>::Shape")];
    for (given, expected) in [
        (
            conflict(Some("Shape"), false),
            named("Shape", OverlapTarget::Extensible),
        ),
        (
            conflict(Some("String"), true),
            named("String", OverlapTarget::Associated),
        ),
        (conflict(None, false), None),
        (conflict(None, true), None),
    ] {
        assert_eq!(
            reported_as(&associated, &[10, 20], given),
            expected,
            "{given:?}"
        );
        let own = reported_as(&[BLANKET, written("std::String")], &[10, 20], given);
        assert_eq!(own, overlap("String", OverlapTarget::Foreign), "{given:?}");
        let param = reported_as(&[BLANKET, written("T")], &[10, 20], given);
        assert_eq!(param, None, "{given:?}");
    }
}

// Property: one impl at the carets is named by its own trait and type, and the messages are passed.
#[test]
fn one_overlap_keeps_its_own_names() {
    let conflict = NamedConflict {
        trait_name: Some("shop::HasArea"),
        ..on("std::String")
    };
    assert_eq!(
        reported_as(&[BLANKET, written("std::String")], &[10, 20], conflict),
        overlap("String", OverlapTarget::Foreign),
    );
}

// Property: the overlap is the same in each order of the impls and of the carets, and also when a
//   caret repeats.
// Concern: an impl that is listed for each of two carets could count as two.
// Handled: an impl counts once.
#[test]
fn neither_order_nor_a_repeated_caret_matters() {
    let expected = overlap("String", OverlapTarget::Foreign);
    let own = written("std::String");
    for impls in [[BLANKET, own], [own, BLANKET]] {
        for carets in [&[10, 20][..], &[20, 10], &[10, 20, 10], &[20, 20, 10]] {
            assert_eq!(reported(&impls, carets), expected, "{impls:?}, {carets:?}");
        }
    }
    // Both impls stand at the one place of a macro call.
    let beside = PlacedImpl { place: 10, ..own };
    assert_eq!(reported(&[BLANKET, beside], &[10]), expected);
    assert_eq!(reported(&[BLANKET, beside], &[10, 10]), expected);
}

// Property: without an impl of the program at the carets, and without the macro's impl of the same
//   trait there, nothing is reported.
#[test]
fn a_conflict_without_that_pair_is_left() {
    let own = written("std::String");
    let another = PlacedImpl {
        impl_did: "another impl",
        ..own
    };
    for (case, impls, carets) in [
        ("no impl", vec![], &[10, 20][..]),
        ("no caret", vec![BLANKET, own], &[]),
        ("the macro's impl alone", vec![BLANKET, own], &[10]),
        ("the program's impl alone", vec![own], &[10, 20]),
        (
            "the macro's impl of another trait",
            vec![
                PlacedImpl {
                    trait_did: "shop::HasSize",
                    ..BLANKET
                },
                own,
            ],
            &[10, 20],
        ),
        ("two of the program", vec![own, another], &[20]),
        (
            "two of the macro",
            vec![
                BLANKET,
                PlacedImpl {
                    is_macros: true,
                    ..own
                },
            ],
            &[10, 20],
        ),
    ] {
        assert_eq!(reported(&impls, carets), None, "{case}");
    }
}

/// The program's impl for `self_ty` that one macro writes at the place of [`written`]'s.
fn beside(impl_did: &'static str, self_ty: &'static str) -> PlacedImpl {
    PlacedImpl {
        impl_did,
        ..written(self_ty)
    }
}

/// The conflict on the type that the messages print as `text`.
fn on(text: &str) -> NamedConflict<'_> {
    NamedConflict {
        self_ty: Some(text),
        ..NamedConflict::default()
    }
}

// Property: of several impls at the carets, the one on the type that the messages name is reported,
//   in each order of them. Without such a type, or with one that no impl is on, there is none.
// Concern: an impl for a type parameter has no overlap to report, and the error can be about it.
// Handled: beside it, the messages have to name the type of another impl.
#[test]
fn the_messages_choose_among_impls_at_one_place() {
    let text = beside("for text", "std::String");
    let number = beside("for a number", "f64");
    let every = beside("for every type", "T");
    for impls in [
        vec![BLANKET, text, number, every],
        vec![every, number, text, BLANKET],
    ] {
        let named = |text| reported_as(&impls, &[10, 20], on(text));
        assert_eq!(
            named("printed String"),
            overlap("String", OverlapTarget::Foreign)
        );
        assert_eq!(named("printed f64"), overlap("f64", OverlapTarget::BuiltIn));
        assert_eq!(named("printed Str"), None);
        assert_eq!(reported(&impls, &[10, 20]), None);
    }
    assert_eq!(reported(&[BLANKET, text, every], &[10, 20]), None);
}

// Property: overlaps that read alike are one, without a type in the messages: the same impl beside
//   a trait that a macro writes twice, and two impls whose types print alike. Two that differ on
//   one printed type give none.
// Concern: the reports of the two errors read alike too, and one is then dropped as a repeat.
// Handled: of several overlaps, the report names the trait and the type as the messages do.
#[test]
fn overlaps_that_read_alike_are_one() {
    let second = PlacedImpl {
        impl_did: "the macro's second impl",
        trait_did: "mall::HasArea",
        ..BLANKET
    };
    let in_mall = PlacedImpl {
        trait_did: "mall::HasArea",
        ..beside("in the mall", "std::String")
    };
    let program = [BLANKET, second, written("std::String"), in_mall];
    let expected = overlap("String", OverlapTarget::Foreign);
    assert_eq!(reported(&program, &[10, 20]), expected);
    let named = NamedConflict {
        trait_name: Some("mall::HasArea"),
        ..NamedConflict::default()
    };
    let other = reported_as(&program, &[10, 20], named).expect("an overlap");
    assert_eq!(other.trait_name, "mall::HasArea");
    let own = beside("the program's String", "shop::String");
    let program = [BLANKET, written("std::String"), own];
    assert_eq!(reported_as(&program, &[10, 20], on("printed String")), None);
}

// Property: an impl for an associated type is chosen only when no impl writes the named type
//   itself.
// Concern: the messages give its type, so it fits every one of them.
// Handled: an impl that writes the type comes first.
#[test]
fn an_associated_type_is_chosen_last() {
    let associated = beside("for a name", "<App as HasNameType>::Name");
    let program = [BLANKET, associated, written("std::String")];
    assert_eq!(
        reported_as(&program, &[10, 20], on("printed String")),
        overlap("String", OverlapTarget::Foreign),
    );
    let other = reported_as(&program, &[10, 20], on("Shape")).expect("an overlap");
    assert_eq!(other.self_ty, "Shape");
    assert_eq!(other.target, OverlapTarget::Extensible);
}

// Property: only the impls at the carets count, so the impl of a payload elsewhere in the program
//   does not stand in the way.
#[test]
fn an_impl_elsewhere_does_not_count() {
    let payload = PlacedImpl {
        impl_did: "the payload's impl",
        place: 30,
        ..written("shop::Circle")
    };
    assert_eq!(
        reported(&[payload, BLANKET, written("std::String")], &[10, 20]),
        overlap("String", OverlapTarget::Foreign),
    );
}

// Property: an impl alone at the carets is reported when another crate's trait is dispatched and
//   the impl is for a type of the program. One of a trait that is not dispatched is left, and so is
//   one beside another impl of the program, which it can conflict with.
#[test]
fn an_impl_of_another_crates_trait_overlaps_alone() {
    let of_trait = |trait_did, self_ty| PlacedImpl {
        trait_did,
        ..written(self_ty)
    };
    let dispatched = of_trait("shapes::HasArea", "shop::Shape");
    assert_eq!(
        reported(&[dispatched], &[20]),
        overlap("Shape", OverlapTarget::Extensible),
    );
    for self_ty in ["std::String", "f64", "T"] {
        let program = [of_trait("shapes::HasArea", self_ty)];
        assert_eq!(reported(&program, &[20]), None, "`{self_ty}`");
    }
    let plain = of_trait("plain::HasArea", "shop::Shape");
    assert_eq!(reported(&[plain], &[20]), None);
    let another = PlacedImpl {
        impl_did: "another impl",
        ..dispatched
    };
    assert_eq!(reported(&[dispatched, another], &[20]), None);
}
