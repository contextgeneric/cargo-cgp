//! Tests for the decision on a log field that is not a `LogValue`, over a program given as lists.

use cargo_cgp_body_mistakes::{
    ClassifyLogFieldNotLogValue as _, LogFieldForm, LogFieldNotLogValue, LogFieldTypeForm as _,
};

use crate::body_mistakes::body_cx::{BY_HAND, CARET, FUNCTION, HOST, ProgramCx, log_call, site};

/// A program with a log call of fields of `types`, whose keys are `a`, `b`, and `c`. A `u32` can be
/// logged.
fn logging(types: &[Option<&'static str>]) -> ProgramCx {
    let fields: Vec<_> = ["a", "b", "c"]
        .into_iter()
        .zip(types.iter().copied())
        .collect();
    ProgramCx {
        log_calls: vec![log_call(&fields)],
        log_values: vec![(FUNCTION, "u32")],
        ..ProgramCx::default()
    }
}

/// The keys and the type of the report on an error about `ty`.
fn reported(program: &ProgramCx, ty: &str) -> Option<(Vec<String>, String)> {
    let mistake = program.classify_log_field_not_log_value(CARET, ty)?;
    let keys = core::iter::once(mistake.field).chain(mistake.other_fields);
    Some((keys.collect(), mistake.ty))
}

/// The answer of [`reported`] for the fields `keys` of the type `ty`.
fn of(keys: &[&str], ty: &str) -> Option<(Vec<String>, String)> {
    let keys = keys.iter().map(|key| (*key).to_owned());
    Some((keys.collect(), format!("written {ty}")))
}

// Property: an error on a type is reported for every field of that type, and left when no field of
//   the call has it.
// Concern: a call with a field that cannot be read has an error for it at the same place, and a
//   report for the other field would hide it.
// Handled: the type of the error is compared, unless one type alone fails and all are read.
#[test]
fn an_error_is_reported_for_the_fields_of_its_type() {
    let (good, user, shop, unread) = (Some("u32"), Some("User"), Some("Shop"), None);
    for (types, ty, expected) in [
        (vec![], "User", None),
        (vec![good, good], "User", None),
        (vec![unread], "User", None),
        (vec![user], "User", of(&["a"], "User")),
        (vec![good, unread, user], "User", of(&["c"], "User")),
        (vec![good, unread, user], "Shop", None),
        (vec![user, good, user], "User", of(&["a", "c"], "User")),
        (vec![user, shop, user], "User", of(&["a", "c"], "User")),
        (vec![user, shop, user], "Shop", of(&["b"], "Shop")),
        (vec![user, shop], "Id", None),
        // The compiler's error on a wrapper is about the type inside.
        (
            vec![good, Some("Box<User>")],
            "User",
            of(&["b"], "Box<User>"),
        ),
        (vec![shop, Some("Box<User>")], "User", None),
    ] {
        let program = logging(&types);
        assert_eq!(reported(&program, ty), expected, "`{ty}` in {types:?}");
    }
    let program = logging(&[user]);
    let elsewhere = program.classify_log_field_not_log_value("another place", "User");
    assert_eq!(elsewhere, None);
}

// Property: the lifetimes of the type are not compared.
#[test]
fn a_type_is_compared_without_its_lifetimes() {
    let program = logging(&[Some("Name<'x>"), Some("Shop")]);
    for ty in ["Name<'_>", "Name<'a>"] {
        assert_eq!(reported(&program, ty), of(&["a"], "Name<'x>"), "`{ty}`");
    }
}

// Property: a type that only another function can log is no `LogValue` here.
#[test]
fn a_type_is_checked_in_the_function_of_its_field() {
    let mut program = logging(&[Some("?User")]);
    program.log_values = vec![("shop::other", "?User")];
    assert!(reported(&program, "?User").is_some());
    program.log_values = vec![(FUNCTION, "?User")];
    assert_eq!(reported(&program, "?User"), None);
}

// Property: the fields of all calls at the caret count, each with the key of its own call. Those of
//   one type and one function are reported together, each key once, and of several functions the
//   first is.
// Concern: a macro of the program can repeat a log call at one place, in one function or in
//   several.
// Handled: the function is compared with the type.
#[test]
fn the_calls_at_one_place_are_searched_together() {
    let mut program = logging(&[]);
    let good = log_call(&[("id", Some("u32")), ("port", Some("u32"))]);
    let first = log_call(&[("shop", Some("Shop")), ("user", Some("User"))]);
    let second = log_call(&[("user", Some("User")), ("buyer", Some("User"))]);
    program.log_calls = vec![good, first, second];
    let both = of(&["user", "buyer"], "User");
    assert_eq!(reported(&program, "User"), both);
    assert_eq!(reported(&program, "Shop"), of(&["shop"], "Shop"));
    program.log_calls[1].1.site.function = "shop::other";
    assert_eq!(reported(&program, "User"), of(&["user"], "User"));
    program.log_calls.swap(1, 2);
    assert_eq!(reported(&program, "User"), both);
}

// Property: the keys are variables exactly when that holds for every reported field, also for one
//   whose key another call has already, and a field of another type does not count.
#[test]
fn every_reported_key_has_to_be_a_variable() {
    let user = Some("User");
    for (others, expected) in [
        (&[][..], true),
        (&[(0, 0)], false),
        (&[(0, 1)], false),
        (&[(1, 0)], false),
        (&[(0, 2)], true),
    ] {
        let mut program = logging(&[]);
        program.log_calls = vec![
            log_call(&[("a", user), ("b", user), ("c", Some("Shop"))]),
            log_call(&[("a", user)]),
        ];
        for &(call, field) in others {
            program.log_calls[call].1.fields[field].is_variable_of_key = false;
        }
        let mistake = program.classify_log_field_not_log_value(CARET, "User");
        let mistake = mistake.expect("two fields are no `LogValue`");
        assert_eq!(mistake.keys_are_variables, expected, "{others:?}");
    }
}

// Property: a field is reported only in the impl of a definition.
#[test]
fn a_field_outside_a_definition_is_left() {
    for (impl_did, expected) in [
        (Some(HOST), of(&["a"], "User")),
        (Some(BY_HAND), None),
        (None, None),
    ] {
        let mut program = logging(&[Some("User")]);
        program.log_calls[0].1.site = site(impl_did);
        assert_eq!(reported(&program, "User"), expected, "{impl_did:?}");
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
    let associated = |ty: &str, trait_name: Option<&str>| {
        let form = LogFieldForm::Abstract {
            function: function(),
            trait_name: trait_name.map(str::to_owned),
        };
        Some((ty.to_owned(), form))
    };
    let concrete = |ty: &str, debug, display| {
        let form = LogFieldForm::Concrete { debug, display };
        Some((format!("written {ty}"), form))
    };
    let generic = |is_named| LogFieldForm::Generic {
        function: function(),
        is_named,
    };
    let program = ProgramCx {
        debug: vec!["Both", "OnlyDebug"],
        display: vec!["Both", "OnlyDisplay"],
        ..ProgramCx::default()
    };
    for (ty, expected) in [
        ("?T", Some(("T".to_owned(), generic(true)))),
        (
            "?impl Debug",
            Some(("impl Debug".to_owned(), generic(false))),
        ),
        (
            "<?Self as shop::HasUserType>::shop::User",
            associated("User", Some("HasUserType")),
        ),
        (
            "<?Items as core::Iterator>::core::Item",
            associated("Item", None),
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
            program.log_field_type_form(ty, FUNCTION, Some("?Self")),
            expected,
            "`{ty}`"
        );
        let whole = logging(&[Some(ty)]);
        let whole = ProgramCx {
            debug: program.debug.clone(),
            display: program.display.clone(),
            ..whole
        };
        let mistake = expected.map(|(ty, form)| LogFieldNotLogValue {
            field: "a".to_owned(),
            other_fields: Vec::new(),
            ty,
            form,
            keys_are_variables: true,
        });
        let found = whole.classify_log_field_not_log_value(CARET, ty);
        assert_eq!(found, mistake, "`{ty}`");
    }
}
