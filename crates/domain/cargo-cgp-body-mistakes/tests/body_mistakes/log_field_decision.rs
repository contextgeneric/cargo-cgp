//! Tests for the decision on a log field that is not a `LogValue`, over a program given as lists.

use cargo_cgp_body_mistakes::{
    ClassifyLogFieldNotLogValue as _, LogField, LogFieldForm, LogFieldNotLogValue,
    LogFieldTypeForm as _,
};

use crate::body_mistakes::body_cx::{BY_HAND, CARET, FUNCTION, HOST, ProgramCx, field, site};

/// A program with a log call of `fields`, whose keys are `a`, `b`, and `c`. A `u32` can be logged.
fn logging(fields: Vec<(&'static str, LogField<ProgramCx>)>) -> ProgramCx {
    ProgramCx {
        fields,
        keys: vec![(CARET, vec!["a", "b", "c"])],
        log_values: vec![(FUNCTION, "u32")],
        ..ProgramCx::default()
    }
}

/// The key and the type of the field that is reported.
fn reported(program: &ProgramCx) -> Option<(String, String)> {
    program
        .classify_log_field_not_log_value(CARET)
        .map(|mistake| (mistake.field, mistake.ty))
}

/// The answer of [`reported`] for the field `key` of the type `ty`.
fn of(key: &str, ty: &str) -> Option<(String, String)> {
    Some((key.to_owned(), format!("written {ty}")))
}

// Property: a field is reported exactly when it alone, of those whose types can be read, is no
//   `LogValue`.
// Concern: rustc reports one error for two failing fields, which would blame one of them.
// Handled: two that fail leave the error.
#[test]
fn a_field_is_reported_when_it_alone_fails() {
    let (good, bad, unread) = (Some("u32"), Some("User"), None);
    for (types, expected) in [
        (vec![], None),
        (vec![good, good], None),
        (vec![unread], None),
        (vec![bad], of("a", "User")),
        (vec![good, unread, bad], of("c", "User")),
        (vec![bad, unread], of("a", "User")),
        (vec![bad, bad], None),
        (vec![bad, good, Some("Shop")], None),
    ] {
        let fields = types.iter().enumerate().map(|(at, ty)| field(at, *ty));
        let program = logging(fields.collect());
        assert_eq!(reported(&program), expected, "{types:?}");
    }
    let program = logging(vec![field(0, bad)]);
    assert_eq!(
        program.classify_log_field_not_log_value("another place"),
        None
    );
}

// Property: a type that only another function can log is no `LogValue` here.
#[test]
fn a_type_is_checked_in_the_function_of_its_field() {
    let mut program = logging(vec![field(0, Some("?User"))]);
    program.log_values = vec![("shop::other", "?User")];
    assert!(program.classify_log_field_not_log_value(CARET).is_some());
    program.log_values = vec![(FUNCTION, "?User")];
    assert_eq!(program.classify_log_field_not_log_value(CARET), None);
}

// Property: no field after the second one that fails is checked.
// Concern: the compiler panics on the check of a type that holds a lifetime of the function, and
//   the error then shows with a note on an internal error.
// Handled: the check runs as the search asks for the next failing field.
#[test]
fn the_check_ends_at_the_second_failing_field() {
    let types = ["User", "Shop", "Option<&'_ str>"];
    let fields = types.iter().enumerate().map(|(at, ty)| field(at, Some(ty)));
    assert_eq!(reported(&logging(fields.collect())), None);
}

// Property: the field takes the first key at its position among the calls at the caret, and
//   there is no report without one.
// Concern: a macro that writes two log calls gives a position two keys.
// Handled: the first call that has the position gives the key, as the function's doc says.
#[test]
fn the_first_key_at_the_position_names_the_field() {
    let mut program = logging(vec![field(1, Some("User"))]);
    for (keys, expected) in [
        (vec![vec!["id"], vec!["who", "user"]], of("user", "User")),
        (
            vec![vec!["id", "shop"], vec!["who", "user"]],
            of("shop", "User"),
        ),
        (vec![vec!["id"]], None),
        (vec![], None),
    ] {
        program.keys = keys.iter().map(|keys| (CARET, keys.clone())).collect();
        assert_eq!(reported(&program), expected, "{keys:?}");
    }
    program.keys = vec![("another place", vec!["who", "user"])];
    assert_eq!(reported(&program), None);
}

// Property: a field is reported only in the impl of a definition.
#[test]
fn a_field_outside_a_definition_is_left() {
    for (impl_did, expected) in [
        (Some(HOST), of("a", "User")),
        (Some(BY_HAND), None),
        (None, None),
    ] {
        let mut program = logging(vec![field(0, Some("User"))]);
        program.fields[0].1.site = site(impl_did);
        assert_eq!(reported(&program), expected, "{impl_did:?}");
    }
}

// Property: the form follows from how the type is written, as the function's doc has it, and a
//   concrete one says which of the two formatting traits the type implements.
// Concern: a bound on the associated type of a concrete type, or on a hidden type, cannot be
//   written in the function.
// Handled: neither has a form, so the error is left.
#[test]
fn the_form_follows_from_how_the_type_is_written() {
    let function = || "parse_port".to_owned();
    let associated = |ty: &str, trait_name: &str| {
        let form = LogFieldForm::Abstract {
            function: function(),
            trait_name: trait_name.to_owned(),
        };
        Some((ty.to_owned(), form))
    };
    let concrete = |ty: &str, debug, display| {
        let form = LogFieldForm::Concrete { debug, display };
        Some((format!("written {ty}"), form))
    };
    let generic = LogFieldForm::Generic {
        function: function(),
    };
    let program = ProgramCx {
        debug: vec!["Both", "OnlyDebug"],
        display: vec!["Both", "OnlyDisplay"],
        ..ProgramCx::default()
    };
    for (ty, expected) in [
        ("?T", Some(("T".to_owned(), generic))),
        (
            "<?Self as shop::HasUserType>::shop::User",
            associated("User", "HasUserType"),
        ),
        (
            "<?Items as core::Iterator>::core::Item",
            associated("Item", "Iterator"),
        ),
        ("<u8 as shop::HasItem>::shop::Item", None),
        ("<<?Self as shop::A>::shop::B as shop::C>::shop::D", None),
        ("impl Debug", None),
        ("Both", concrete("Both", true, true)),
        ("OnlyDebug", concrete("OnlyDebug", true, false)),
        ("OnlyDisplay", concrete("OnlyDisplay", false, true)),
        ("Neither", concrete("Neither", false, false)),
    ] {
        assert_eq!(
            program.log_field_type_form(ty, FUNCTION),
            expected,
            "`{ty}`"
        );
        let whole = logging(vec![field(0, Some(ty))]);
        let whole = ProgramCx {
            debug: program.debug.clone(),
            display: program.display.clone(),
            ..whole
        };
        let mistake = expected.map(|(ty, form)| LogFieldNotLogValue {
            field: "a".to_owned(),
            ty,
            form,
        });
        let found = whole.classify_log_field_not_log_value(CARET);
        assert_eq!(found, mistake, "`{ty}`");
    }
}
