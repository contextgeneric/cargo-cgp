//! The causes that the read of a field by value states, over a program given as lists.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_fields::{
    CanNameCopiedField as _, CanNameCopiedFieldMismatch as _, CopiedFieldFix, CopiedFieldNotCopy,
    FieldTypeMismatch, OwnedGetter,
};

use super::fact_cx::TestTy::{self, Builder, Getter, Index, Named, Symbol};
use super::fact_cx::{TestBound, TestFactCx};
use super::field_cause::{GIVEN, requiring};

/// A program where `App` has the field `name`, a `String`, which can be cloned.
fn program() -> TestFactCx {
    TestFactCx {
        fields: vec![("App", "name", Named("String"))],
        cloneable: vec![Named("String")],
        settled: vec![(GIVEN, Named("String"))],
        ..TestFactCx::default()
    }
}

/// The read of the field `tag` of `context` by `getter`.
fn read(getter: OwnedGetter, context: TestTy, tag: TestTy) -> TestBound {
    TestBound {
        ty: Getter(getter),
        trait_name: "ValueGetter",
        arg: tag,
        context: Some(context),
    }
}

/// The read of the field `name` of `App` by a copy.
fn copy_of_name() -> TestBound {
    read(OwnedGetter::Copy, Named("App"), Symbol("name"))
}

/// The requirement that `ty` implements `trait_name`.
fn requirement(ty: TestTy, trait_name: &'static str) -> TestBound {
    TestBound {
        ty,
        trait_name,
        arg: ty,
        context: None,
    }
}

// Property: a copy of a field that is not `Copy` names the field, its struct, and its type, with
//   how to borrow it and whether to clone it. A builder's field is named on its struct.
#[test]
fn a_copy_of_a_field_names_the_field() {
    let mut cx = program();
    let failing = [requirement(Named("String"), "Copy")];
    let mut cause = CopiedFieldNotCopy {
        field: "name".to_owned(),
        owner: "App".to_owned(),
        field_ty: "String".to_owned(),
        fix: CopiedFieldFix {
            borrow: BorrowShape::Str,
            clone: true,
        },
    };
    for context in [Named("App"), Builder("App")] {
        let node = read(OwnedGetter::Copy, context, Symbol("name"));
        let found = cx.copied_field_not_copy(node, &failing);
        assert_eq!(found.as_ref(), Some(&cause), "on {context:?}");
    }
    cx.cloneable.clear();
    cause.fix.clone = false;
    let found = cx.copied_field_not_copy(copy_of_name(), &failing);
    assert_eq!(found, Some(cause));
}

// Property: the read states a cause exactly when `Copy` is the one requirement that fails, on a
//   type that is known.
#[test]
fn only_a_failing_copy_alone_is_a_cause() {
    let mut cx = program();
    cx.open = vec![Named("T")];
    let copy = requirement(Named("String"), "Copy");
    let rare = requirement(Named("String"), "Rare");
    for failing in [
        &[][..],
        &[copy, rare],
        &[rare, copy],
        &[copy, copy],
        &[rare],
        &[requirement(Named("T"), "Copy")],
    ] {
        let found = cx.copied_field_not_copy(copy_of_name(), failing);
        assert_eq!(found, None, "{failing:?}");
    }
    assert!(cx.copied_field_not_copy(copy_of_name(), &[copy]).is_some());
}

// Property: only a copy that names its field states the cause. A clone reads a field that is not
//   `Copy`, and a tag by position names none.
#[test]
fn only_a_copy_that_names_its_field_is_a_cause() {
    let cx = program();
    let failing = [requirement(Named("String"), "Copy")];
    let other = TestBound {
        trait_name: "FieldGetter",
        ..copy_of_name()
    };
    for node in [
        read(OwnedGetter::Clone, Named("App"), Symbol("name")),
        read(OwnedGetter::Copy, Named("App"), Index(0)),
        other,
    ] {
        assert_eq!(cx.copied_field_not_copy(node, &failing), None, "{node:?}");
    }
}

// Property: a mismatch of either getter's value names the field with both types, on the struct that
//   declares it. A field that no struct declares is one of the type that is read, as an impl of
//   `HasField` by hand gives it.
#[test]
fn a_getter_of_another_type_names_the_field() {
    let cx = program();
    let cause = FieldTypeMismatch {
        name: "name".to_owned(),
        owner: "App".to_owned(),
        expected: "u8".to_owned(),
        expected_normalized: None,
        actual: "String".to_owned(),
    };
    for getter in [OwnedGetter::Copy, OwnedGetter::Clone] {
        for context in [Named("App"), Builder("App")] {
            let mismatch = requiring(read(getter, context, Symbol("name")), Named("u8"));
            let found = cx.copied_field_type_mismatch(&mismatch);
            assert_eq!(found.as_ref(), Some(&cause), "{getter:?} on {context:?}");
        }
        let undeclared = read(getter, Named("App"), Symbol("age"));
        let found = cx.copied_field_type_mismatch(&requiring(undeclared, Named("u8")));
        let of_impl = FieldTypeMismatch {
            name: "age".to_owned(),
            ..cause.clone()
        };
        assert_eq!(found, Some(of_impl), "{getter:?}");
    }
}

// Property: a mismatch is no field's where the tag names none, and where the trait is no owned
//   getter's.
#[test]
fn another_mismatch_is_no_fields() {
    let cx = program();
    let other = TestBound {
        trait_name: "HasErrorType",
        ..copy_of_name()
    };
    for bound in [read(OwnedGetter::Copy, Named("App"), Index(0)), other] {
        let mismatch = requiring(bound, Named("u8"));
        assert_eq!(cx.copied_field_type_mismatch(&mismatch), None, "{bound:?}");
    }
}
