//! Tests for the decision on an impl that overlaps a `#[cgp_auto_dispatch]` trait's blanket impl,
//! over a program given as a list.

use cargo_cgp_dispatch_overlaps::{
    AutoDispatchOverlap, ClassifyAutoDispatchOverlap as _, OverlapTarget,
};

use crate::dispatch_overlaps::overlap_cx::{BLANKET, OverlapCx, PlacedImpl, written};

/// What is reported for a conflict of `impls`, with the carets `carets`.
fn reported(impls: &[PlacedImpl], carets: &[u32]) -> Option<AutoDispatchOverlap> {
    let program = OverlapCx {
        impls: impls.to_vec(),
    };
    program.classify_auto_dispatch_overlap(carets)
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
//   program's crate, else one of another crate, and an impl for any other kind of type is left.
// Concern: a type of the program that is named `Nil` could read as CGP's.
// Handled: the type is asked for, and not its name.
#[test]
fn the_target_follows_from_the_type_of_the_impl() {
    for (self_ty, expected) in [
        ("cgp::Nil", overlap("Nil", OverlapTarget::Nil)),
        ("shop::Nil", overlap("Nil", OverlapTarget::Extensible)),
        ("shop::Shape", overlap("Shape", OverlapTarget::Extensible)),
        ("std::String", overlap("String", OverlapTarget::Foreign)),
        ("f64", None),
    ] {
        let program = [BLANKET, written(self_ty)];
        assert_eq!(reported(&program, &[10, 20]), expected, "`{self_ty}`");
    }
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

// Property: without exactly two impls at the carets, or without one of each kind, nothing is
//   reported.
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
        ("three impls", vec![BLANKET, own, another], &[10, 20]),
        ("two of the program", vec![own, another], &[20]),
        (
            "two with a walk",
            vec![
                BLANKET,
                PlacedImpl {
                    has_walk: true,
                    ..own
                },
            ],
            &[10, 20],
        ),
    ] {
        assert_eq!(reported(&impls, carets), None, "{case}");
    }
}

// Property: an impl with a bound on a walk counts as the macro's, whoever wrote it.
// Concern: a program can name the hidden walk in a `where` clause of its own.
// Handled: nothing. The report is then wrong, and no program needs such a bound.
#[test]
fn an_impl_of_the_program_with_a_walk_counts_as_the_macros() {
    let bounded = PlacedImpl {
        impl_did: "the program's impl with a walk",
        place: 30,
        has_walk: true,
        ..written("shop::Wrap")
    };
    assert_eq!(
        reported(&[bounded, written("shop::Wrap")], &[20, 30]),
        overlap("Wrap", OverlapTarget::Extensible),
    );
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
