//! The causes that the read of a field by value states, over a program given as lists.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_fields::{
    CanNameCopiedField as _, CanNameCopiedFieldMismatch as _, CanTellReadSource as _,
    CopiedFieldFix, CopiedFieldNotCopy, FieldTypeMismatch, OwnedGetter, ReadAs, ReadSource,
    RequiredAssocType,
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
            source: None,
            read_as: None,
        },
    };
    for context in [Named("App"), Builder("App")] {
        let node = read(OwnedGetter::Copy, context, Symbol("name"));
        let found = cx.copied_field_not_copy(node, None, &failing);
        assert_eq!(found.as_ref(), Some(&cause), "on {context:?}");
    }
    cx.cloneable.clear();
    cause.fix.clone = false;
    let found = cx.copied_field_not_copy(copy_of_name(), None, &failing);
    assert_eq!(found, Some(cause));
}

/// The bound of the trait of a function on `ty`, as a `#[cgp_fn]` gives it, with `arg` for its type
/// parameter.
fn function_on(ty: TestTy, arg: TestTy) -> TestBound {
    TestBound {
        ty,
        trait_name: "UserName",
        arg,
        context: Some(arg),
    }
}

/// The bound that a provider serves `context`, with `arg` for the parameter of its component.
fn provider_for(context: Option<TestTy>, arg: TestTy) -> TestBound {
    TestBound {
        ty: Named("ReadUserName"),
        trait_name: "RequestReader",
        arg,
        context,
    }
}

// Property: the postcondition of read_source, for each kind of impl that asks for a read, and for
//   the read of a field of the context, of its builder, and of an argument.
//
// Concern: a `#[cgp_fn]` with a type parameter has the shape of a provider trait's bound, whose
//   first argument is the context.
// Handled: only the trait of a component takes its context from the arguments. The functions here
//   have the request in that place.
#[test]
fn a_read_is_from_the_context_exactly_when_the_impl_is_on_the_owner() {
    let cx = TestFactCx {
        provider_traits: vec!["RequestReader"],
        ..program()
    };
    let (app, request) = (Named("App"), Named("Request"));
    let context = Some(ReadSource::Context);
    let argument = Some(ReadSource::Argument);
    for (owner, parent, source) in [
        (app, function_on(app, request), context),
        (request, function_on(app, request), argument),
        (app, function_on(Builder("App"), request), context),
        (Builder("App"), function_on(app, request), context),
        (app, provider_for(Some(app), request), context),
        (request, provider_for(Some(app), request), argument),
        (request, provider_for(Some(request), app), context),
        (app, provider_for(None, request), None),
    ] {
        let found = cx.read_source(owner, Some(parent));
        assert_eq!(found, source, "{owner:?} for {parent:?}");
        assert_eq!(cx.read_source(owner, None), None, "{owner:?}");
    }
}

// Property: the cause of a copied field has the source of its read.
// Relies on: the postcondition of read_source.
#[test]
fn a_copy_of_a_field_has_the_source_of_its_read() {
    let failing = [requirement(Named("String"), "Copy")];
    let parent = Some(function_on(Named("Other"), Named("App")));
    let found = program().copied_field_not_copy(copy_of_name(), parent, &failing);
    let source = found.map(|cause| cause.fix.source);
    assert_eq!(source, Some(Some(ReadSource::Argument)));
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
        let found = cx.copied_field_not_copy(copy_of_name(), None, failing);
        assert_eq!(found, None, "{failing:?}");
    }
    assert!(
        cx.copied_field_not_copy(copy_of_name(), None, &[copy])
            .is_some()
    );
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
        assert_eq!(
            cx.copied_field_not_copy(node, None, &failing),
            None,
            "{node:?}"
        );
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

// Property: the cause of a copied field names the associated type that the impl above reads the
//   field as, with the arguments of its trait and the type that it belongs to. It names none for a
//   field that the impl reads as another type, and none where no impl is known.
#[test]
fn a_copy_of_a_field_names_the_type_that_it_is_read_as() {
    let failing = [requirement(Named("String"), "Copy")];
    let scalar = |params| RequiredAssocType::<TestFactCx> {
        owner: Named("App"),
        trait_did: "HasScalarType",
        assoc: "Scalar",
        params,
    };
    let reads_as = |tag, params, parent| {
        let cx = TestFactCx {
            read_as: vec![("UserName", Symbol(tag), scalar(params))],
            ..program()
        };
        let found = cx.copied_field_not_copy(copy_of_name(), parent, &failing);
        found.expect("the field is not `Copy`").fix.read_as
    };
    let parent = Some(function_on(Named("App"), Named("App")));
    let named = |trait_name: &str| {
        Some(ReadAs {
            name: "Scalar".to_owned(),
            trait_name: trait_name.to_owned(),
            context: "App".to_owned(),
        })
    };
    assert_eq!(reads_as("name", vec![], parent), named("HasScalarType"));
    let params = vec![Named("u8"), Named("u16")];
    let with_params = named("HasScalarType<u8, u16>");
    assert_eq!(reads_as("name", params, parent), with_params);
    assert_eq!(reads_as("title", vec![], parent), None);
    assert_eq!(reads_as("name", vec![], None), None);
}
