//! Tests for the mistakes in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).
//!
//! Each mistake's header and help are pure functions over its rustc-free model, driven here over
//! hand-built values. The decisions fill the models in from the body.

use cargo_cgp_body_mistakes::{
    LogFieldForm, LogFieldNotLogValue, QuestionMarkOnForeignError, UntypedRaise, WrapForeignError,
    log_field_not_log_value_help, plan_log_field_not_log_value,
    plan_question_mark_on_foreign_error, plan_untyped_raise, plan_wrap_foreign_error,
    question_mark_on_foreign_error_help, untyped_raise_help, wrap_foreign_error_help,
};

// Property: a `?` on a foreign error names the error, and its help raises it with the magic
//   method, typed when the impl declares no raise bound for the source, since an untyped call
//   would fail next.
#[test]
fn question_mark_on_foreign_error_raises_the_error_typed_when_undeclared() {
    let declared = QuestionMarkOnForeignError {
        source: "ParseIntError".to_owned(),
        declared: true,
    };
    assert_eq!(
        plan_question_mark_on_foreign_error(&declared),
        "[CGP-E080] `?` cannot convert a `ParseIntError` into the context's abstract `Error`",
    );
    assert_eq!(
        question_mark_on_foreign_error_help(&declared),
        "raise it with `.raise_error()?`, a magic method of `#[handle_error]`",
    );
    let undeclared = QuestionMarkOnForeignError {
        source: "ParseIntError".to_owned(),
        declared: false,
    };
    assert_eq!(
        question_mark_on_foreign_error_help(&undeclared),
        "raise it with `.raise_error::<ParseIntError>()?`, a magic method of `#[handle_error]`",
    );
}

// Property: an untyped `.raise_error()` names its function, and its help names both fixes with the
//   receiver's error type, or `E` when the tool does not read it.
#[test]
fn untyped_raise_names_the_source_or_a_placeholder() {
    let read = UntypedRaise {
        function: "parse_level".to_owned(),
        source: Some("ParseIntError".to_owned()),
        wraps: false,
    };
    assert_eq!(
        plan_untyped_raise(&read),
        "[CGP-E081] `.raise_error()` raises a source error type that `parse_level` does not declare",
    );
    assert_eq!(
        untyped_raise_help(&read),
        "list the type in the attribute, as `#[handle_error(ParseIntError)]`, or name it at \
         the call, as `.raise_error::<ParseIntError>()`",
    );
    let unread = UntypedRaise {
        function: "parse_level".to_owned(),
        source: None,
        wraps: false,
    };
    assert_eq!(
        untyped_raise_help(&unread),
        "list the type in the attribute, as `#[handle_error(E)]`, or name it at the call, as \
         `.raise_error::<E>()`",
    );
}

// Property: an untyped `.raise_and_wrap_error()` is named so, and its help keeps the message.
#[test]
fn untyped_raise_and_wrap_keeps_its_message() {
    let mistake = UntypedRaise {
        function: "parse_level".to_owned(),
        source: Some("ParseIntError".to_owned()),
        wraps: true,
    };
    assert_eq!(
        plan_untyped_raise(&mistake),
        "[CGP-E081] `.raise_and_wrap_error()` raises a source error type that `parse_level` does \
         not declare",
    );
    assert_eq!(
        untyped_raise_help(&mistake),
        "list the type in the attribute, as `#[handle_error(ParseIntError)]`, or name it at \
         the call, as `.raise_and_wrap_error::<ParseIntError>(…)`",
    );
}

// Property: `.wrap_error()` on a foreign error names the error, and its help raises and wraps it
//   in one call.
#[test]
fn wrap_error_on_foreign_error_raises_and_wraps_it() {
    let mistake = WrapForeignError {
        source: "ParseIntError".to_owned(),
    };
    assert_eq!(
        plan_wrap_foreign_error(&mistake),
        "[CGP-E082] `.wrap_error()` wraps the context's abstract `Error`, but this `Result` holds a \
         `ParseIntError`",
    );
    assert_eq!(
        wrap_foreign_error_help(&mistake),
        "raise and wrap it in one call: replace `.wrap_error(…)` with \
         `.raise_and_wrap_error::<ParseIntError>(…)`",
    );
}

fn log_field(form: LogFieldForm) -> LogFieldNotLogValue {
    LogFieldNotLogValue {
        field: "user".to_owned(),
        ty: "User".to_owned(),
        form,
    }
}

// Property: a concrete log field's help names a shorthand only for each formatting trait its type
//   implements, `Debug` before `Display`, and is left out when it implements neither.
#[test]
fn concrete_log_field_names_each_shorthand_its_type_allows() {
    let help = |debug, display| {
        log_field_not_log_value_help(&log_field(LogFieldForm::Concrete { debug, display }))
    };
    assert_eq!(
        plan_log_field_not_log_value(&log_field(LogFieldForm::Concrete {
            debug: true,
            display: false,
        })),
        "[CGP-E083] the log field `user` has the type `User`, which is not a `LogValue`",
    );
    assert_eq!(
        help(true, false).as_deref(),
        Some("with `#[handle_log]`'s macros, log it through `Debug`, as `?user`"),
    );
    assert_eq!(
        help(false, true).as_deref(),
        Some("with `#[handle_log]`'s macros, log it through `Display`, as `%user`"),
    );
    assert_eq!(
        help(true, true).as_deref(),
        Some(
            "with `#[handle_log]`'s macros, log it through `Debug`, as `?user`, or through \
             `Display`, as `%user`"
        ),
    );
    assert_eq!(
        help(false, false),
        None,
        "no shorthand logs a type without either trait"
    );
}

// Property: an abstract or generic log field names the function that lacks the bound, and its help
//   bounds the type by `LogValue`, with its import, or by `Debug` with the `?` shorthand.
#[test]
fn abstract_and_generic_log_fields_bound_their_type() {
    let abstract_field = log_field(LogFieldForm::Abstract {
        function: "greet_user".to_owned(),
        trait_name: "HasUserType".to_owned(),
    });
    assert_eq!(
        plan_log_field_not_log_value(&abstract_field),
        "[CGP-E083] the log field `user` has the abstract type `User`, which `greet_user` does not \
         bound by `LogValue`",
    );
    assert_eq!(
        log_field_not_log_value_help(&abstract_field).as_deref(),
        Some(
            "bound it, as `#[uses(HasUserType<User: LogValue>)]` with `use cgp::core::log::LogValue;`, \
             or as `#[uses(HasUserType<User: core::fmt::Debug>)]` and log it as `?user`"
        ),
    );
    let generic_field = LogFieldNotLogValue {
        field: "value".to_owned(),
        ty: "T".to_owned(),
        form: LogFieldForm::Generic {
            function: "show_value".to_owned(),
        },
    };
    assert_eq!(
        plan_log_field_not_log_value(&generic_field),
        "[CGP-E083] the log field `value` has the generic type `T`, which `show_value` does not \
         bound by `LogValue`",
    );
    assert_eq!(
        log_field_not_log_value_help(&generic_field).as_deref(),
        Some(
            "bound it, as `T: LogValue` with `use cgp::core::log::LogValue;`, or as \
             `T: core::fmt::Debug` and log it as `?value`"
        ),
    );
}
