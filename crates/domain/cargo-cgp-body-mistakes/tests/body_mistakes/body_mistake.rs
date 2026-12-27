//! Tests for the mistakes in a body that `#[handle_error]` or `#[handle_log]` rewrites
//! (`[CGP-E080]` to `[CGP-E083]`).
//!
//! The providers of each mistake's header and helps run here over hand-built values of its
//! rustc-free model. The decisions fill the models in from the body.

use cargo_cgp_body_mistakes::{
    HelpLogFieldNotLogValue, HelpQuestionMarkOnForeignError, HelpUntypedRaise,
    HelpWrapForeignError, LogFieldForm, LogFieldNotLogValue, PlanLogFieldNotLogValue,
    PlanQuestionMarkOnForeignError, PlanUntypedRaise, PlanWrapForeignError,
    QuestionMarkOnForeignError, RaisedBy, SourceError, UntypedRaise, WrapForeignError,
    raise_bound_text,
};
use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};

/// The source `ParseIntError`, which `raised_by` makes a magic method raise.
fn parse_int_error(raised_by: RaisedBy) -> SourceError {
    SourceError {
        ty: "ParseIntError".to_owned(),
        raised_by,
    }
}

/// A source that borrows, with the bound that it needs.
fn misread() -> SourceError {
    SourceError {
        ty: "Misread<'_>".to_owned(),
        raised_by: RaisedBy::BoundOverLifetimes("for<'a> CanRaiseError<Misread<'a>>".to_owned()),
    }
}

// Property: a `?` on a foreign error names the error, and its help raises it with the magic
//   method, typed when the impl declares no raise bound for the source, since an untyped call
//   would fail next.
#[test]
fn question_mark_on_foreign_error_raises_the_error_typed_when_undeclared() {
    let declared = QuestionMarkOnForeignError {
        source: parse_int_error(RaisedBy::DeclaredBound),
    };
    assert_eq!(
        PlanQuestionMarkOnForeignError::plan_class(&(), &declared).header,
        "[CGP-E080] `?` cannot convert a `ParseIntError` into the context's abstract `Error`",
    );
    assert_eq!(
        HelpQuestionMarkOnForeignError::class_helps(&(), &declared),
        ["raise it with `.raise_error()?`, a magic method of `#[handle_error]`"],
    );
    let undeclared = QuestionMarkOnForeignError {
        source: parse_int_error(RaisedBy::NamedType),
    };
    assert_eq!(
        HelpQuestionMarkOnForeignError::class_helps(&(), &undeclared),
        ["raise it with `.raise_error::<ParseIntError>()?`, a magic method of `#[handle_error]`"],
    );
}

// Property: an untyped `.raise_error()` names its function, and its help names both fixes with the
//   receiver's error type, or `E` when the tool does not read it.
#[test]
fn untyped_raise_names_the_source_or_a_placeholder() {
    let read = UntypedRaise {
        function: "parse_level".to_owned(),
        source: Some(parse_int_error(RaisedBy::NamedType)),
        wraps: false,
    };
    assert_eq!(
        PlanUntypedRaise::plan_class(&(), &read).header,
        "[CGP-E081] `.raise_error()` raises a source error type that `parse_level` does not declare",
    );
    assert_eq!(
        HelpUntypedRaise::class_helps(&(), &read),
        [
            "list the type in the attribute, as `#[handle_error(ParseIntError)]`, or name it at \
             the call, as `.raise_error::<ParseIntError>()`"
        ],
    );
    let unread = UntypedRaise {
        function: "parse_level".to_owned(),
        source: None,
        wraps: false,
    };
    assert_eq!(
        HelpUntypedRaise::class_helps(&(), &unread),
        [
            "list the type in the attribute, as `#[handle_error(E)]`, or name it at the call, as \
             `.raise_error::<E>()`"
        ],
    );
}

// Property: for a source that borrows, each help declares the bound over its lifetimes and calls
//   the magic method without a type, while the header names the type as it is.
#[test]
fn a_source_that_borrows_is_declared_by_a_bound() {
    let question = QuestionMarkOnForeignError { source: misread() };
    assert_eq!(
        PlanQuestionMarkOnForeignError::plan_class(&(), &question).header,
        "[CGP-E080] `?` cannot convert a `Misread<'_>` into the context's abstract `Error`",
    );
    assert_eq!(
        HelpQuestionMarkOnForeignError::class_helps(&(), &question),
        [
            "raise it with `.raise_error()?`, a magic method of `#[handle_error]`, and declare the \
             type for every lifetime, as `#[uses(for<'a> CanRaiseError<Misread<'a>>)]`"
        ],
    );
    for wraps in [false, true] {
        let raise = UntypedRaise {
            function: "ask".to_owned(),
            source: Some(misread()),
            wraps,
        };
        assert_eq!(
            HelpUntypedRaise::class_helps(&(), &raise),
            [
                "declare the type for every lifetime, as `#[uses(for<'a> CanRaiseError<Misread<'a>>)]`"
            ],
        );
    }
    let wrap = WrapForeignError { source: misread() };
    assert_eq!(
        HelpWrapForeignError::class_helps(&(), &wrap),
        [
            "raise and wrap it in one call: replace `.wrap_error(…)` with \
             `.raise_and_wrap_error(…)`, and declare the type for every lifetime, as \
             `#[uses(for<'a> CanRaiseError<Misread<'a>>)]`"
        ],
    );
}

// Property: a `.wrap_error()` on a source that a bound declares becomes a call without a type.
#[test]
fn a_declared_source_is_wrapped_without_its_type() {
    let wrap = WrapForeignError {
        source: parse_int_error(RaisedBy::DeclaredBound),
    };
    assert_eq!(
        HelpWrapForeignError::class_helps(&(), &wrap),
        ["raise and wrap it in one call: replace `.wrap_error(…)` with `.raise_and_wrap_error(…)`"],
    );
}

// Property: the bound ranges over each lifetime, by the trait that fits the function.
#[test]
fn a_raise_bound_ranges_over_each_lifetime() {
    let one = ["'a".to_owned()];
    let two = ["'a".to_owned(), "'b".to_owned()];
    assert_eq!(
        raise_bound_text(&one, "&'a str", true),
        "for<'a> CanRaiseErrorWithContext<&'a str>",
    );
    assert_eq!(
        raise_bound_text(&two, "Pair<'a, 'b>", false),
        "for<'a, 'b> CanRaiseError<Pair<'a, 'b>>",
    );
}

// Property: an untyped `.raise_and_wrap_error()` is named so, and its help keeps the message.
#[test]
fn untyped_raise_and_wrap_keeps_its_message() {
    let mistake = UntypedRaise {
        function: "parse_level".to_owned(),
        source: Some(parse_int_error(RaisedBy::NamedType)),
        wraps: true,
    };
    assert_eq!(
        PlanUntypedRaise::plan_class(&(), &mistake).header,
        "[CGP-E081] `.raise_and_wrap_error()` raises a source error type that `parse_level` does \
         not declare",
    );
    assert_eq!(
        HelpUntypedRaise::class_helps(&(), &mistake),
        [
            "list the type in the attribute, as `#[handle_error(ParseIntError)]`, or name it at \
             the call, as `.raise_and_wrap_error::<ParseIntError>(…)`"
        ],
    );
}

// Property: `.wrap_error()` on a foreign error names the error, and its help raises and wraps it
//   in one call.
#[test]
fn wrap_error_on_foreign_error_raises_and_wraps_it() {
    let mistake = WrapForeignError {
        source: parse_int_error(RaisedBy::NamedType),
    };
    assert_eq!(
        PlanWrapForeignError::plan_class(&(), &mistake).header,
        "[CGP-E082] `.wrap_error()` wraps the context's abstract `Error`, but this `Result` holds \
         a `ParseIntError`",
    );
    assert_eq!(
        HelpWrapForeignError::class_helps(&(), &mistake),
        [
            "raise and wrap it in one call: replace `.wrap_error(…)` with \
             `.raise_and_wrap_error::<ParseIntError>(…)`"
        ],
    );
}

fn log_field(form: LogFieldForm) -> LogFieldNotLogValue {
    LogFieldNotLogValue {
        field: "user".to_owned(),
        other_fields: Vec::new(),
        ty: "User".to_owned(),
        form,
        keys_are_variables: true,
    }
}

// Property: a concrete log field's help names a shorthand only for each formatting trait its type
//   implements, `Debug` before `Display`, and is left out when it implements neither.
#[test]
fn concrete_log_field_names_each_shorthand_its_type_allows() {
    let help = |debug, display| {
        HelpLogFieldNotLogValue::class_helps(
            &(),
            &log_field(LogFieldForm::Concrete { debug, display }),
        )
    };
    assert_eq!(
        PlanLogFieldNotLogValue::plan_class(
            &(),
            &log_field(LogFieldForm::Concrete {
                debug: true,
                display: false,
            })
        )
        .header,
        "[CGP-E083] the log field `user` has the type `User`, which is not a `LogValue`",
    );
    assert_eq!(
        help(true, false),
        ["with `#[handle_log]`'s macros, log it through `Debug`, as `?user`"],
    );
    assert_eq!(
        help(false, true),
        ["with `#[handle_log]`'s macros, log it through `Display`, as `%user`"],
    );
    assert_eq!(
        help(true, true),
        [
            "with `#[handle_log]`'s macros, log it through `Debug`, as `?user`, or through \
             `Display`, as `%user`"
        ],
    );
    assert!(
        help(false, false).is_empty(),
        "no shorthand logs a type without either trait"
    );
}

// Property: an abstract or generic log field names the function that lacks the bound, and its help
//   bounds the type by `LogValue`, with its import, or by `Debug` with the `?` shorthand.
#[test]
fn abstract_and_generic_log_fields_bound_their_type() {
    let abstract_field = log_field(LogFieldForm::Abstract {
        function: "greet_user".to_owned(),
        trait_name: Some("HasUserType".to_owned()),
    });
    assert_eq!(
        PlanLogFieldNotLogValue::plan_class(&(), &abstract_field).header,
        "[CGP-E083] the log field `user` has the abstract type `User`, which `greet_user` does not \
         bound by `LogValue`",
    );
    assert_eq!(
        HelpLogFieldNotLogValue::class_helps(&(), &abstract_field),
        [
            "bound it, as `#[uses(HasUserType<User: LogValue>)]` with `use \
             cgp::core::log::LogValue;`, or as `#[uses(HasUserType<User: core::fmt::Debug>)]` and \
             log it as `?user`"
        ],
    );
    let generic_field = LogFieldNotLogValue {
        field: "value".to_owned(),
        other_fields: Vec::new(),
        ty: "T".to_owned(),
        form: LogFieldForm::Generic {
            function: "show_value".to_owned(),
            is_named: true,
        },
        keys_are_variables: true,
    };
    assert_eq!(
        PlanLogFieldNotLogValue::plan_class(&(), &generic_field).header,
        "[CGP-E083] the log field `value` has the generic type `T`, which `show_value` does not \
         bound by `LogValue`",
    );
    assert_eq!(
        HelpLogFieldNotLogValue::class_helps(&(), &generic_field),
        [
            "bound it, as `T: LogValue` with `use cgp::core::log::LogValue;`, or as `T: \
             core::fmt::Debug` and log it as `?value`"
        ],
    );
}

// Property: the help is there exactly when each part of it can be written: the shorthands, for
//   which the keys have to be variables, and the bound, for which the type needs a name or a trait
//   of the context. The header does not depend on that.
#[test]
fn a_help_that_cannot_be_written_is_left_out() {
    let function = || "greet_user".to_owned();
    let generic = |is_named| LogFieldForm::Generic {
        function: function(),
        is_named,
    };
    let associated = |trait_name: Option<&str>| LogFieldForm::Abstract {
        function: function(),
        trait_name: trait_name.map(str::to_owned),
    };
    let concrete = LogFieldForm::Concrete {
        debug: true,
        display: true,
    };
    for (form, unwritable) in [
        (concrete, None),
        (generic(true), Some(generic(false))),
        (associated(Some("HasUserType")), Some(associated(None))),
    ] {
        let whole = log_field(form);
        assert!(HelpLogFieldNotLogValue::class_helps(&(), &whole).len() == 1);
        let without_variable = LogFieldNotLogValue {
            keys_are_variables: false,
            ..whole.clone()
        };
        for without in unwritable
            .map(log_field)
            .into_iter()
            .chain([without_variable])
        {
            let helps = HelpLogFieldNotLogValue::class_helps(&(), &without);
            assert!(helps.is_empty(), "{without:?}");
            assert_eq!(
                PlanLogFieldNotLogValue::plan_class(&(), &without).header,
                PlanLogFieldNotLogValue::plan_class(&(), &whole).header
            );
        }
    }
}

// Property: several fields of one type are all named, in the header and in the shorthands of the
//   help, whatever the form of the type is.
#[test]
fn several_log_fields_of_one_type_are_all_named() {
    let of = |others: &[&str], form| LogFieldNotLogValue {
        other_fields: others.iter().map(|other| (*other).to_owned()).collect(),
        ..log_field(form)
    };
    let both = LogFieldForm::Concrete {
        debug: true,
        display: true,
    };
    let pair = of(&["buyer"], both.clone());
    assert_eq!(
        PlanLogFieldNotLogValue::plan_class(&(), &pair).header,
        "[CGP-E083] the log fields `user` and `buyer` have the type `User`, which is not a \
         `LogValue`",
    );
    assert_eq!(
        HelpLogFieldNotLogValue::class_helps(&(), &pair),
        [
            "with `#[handle_log]`'s macros, log them through `Debug`, as `?user` and `?buyer`, or \
             through `Display`, as `%user` and `%buyer`"
        ],
    );
    assert!(
        PlanLogFieldNotLogValue::plan_class(&(), &of(&["buyer", "seller"], both))
            .header
            .contains("the log fields `user`, `buyer`, and `seller` have the type")
    );
    let function = || "greet_user".to_owned();
    let generic = LogFieldForm::Generic {
        function: function(),
        is_named: true,
    };
    let abstract_type = LogFieldForm::Abstract {
        function: function(),
        trait_name: Some("HasUserType".to_owned()),
    };
    for (form, kind) in [(generic, "generic"), (abstract_type, "abstract")] {
        let pair = of(&["buyer"], form);
        assert_eq!(
            PlanLogFieldNotLogValue::plan_class(&(), &pair).header,
            format!(
                "[CGP-E083] the log fields `user` and `buyer` have the {kind} type `User`, which \
                 `greet_user` does not bound by `LogValue`"
            ),
        );
        let helps = HelpLogFieldNotLogValue::class_helps(&(), &pair);
        assert!(
            matches!(&helps[..], [help] if help.ends_with("log them as `?user` and `?buyer`")),
            "{helps:?}"
        );
    }
}
