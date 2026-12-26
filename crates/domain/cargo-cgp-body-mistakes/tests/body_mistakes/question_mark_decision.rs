//! Tests for the decision on a `?` on a foreign error, over a program given as lists.

use cargo_cgp_body_mistakes::{
    BodySite, ClassifyQuestionMarkOnForeignError as _, IsContextError as _,
    QuestionMarkOnForeignError,
};

use crate::body_mistakes::body_cx::{
    ABSTRACT, BY_HAND, CARET, CONCRETE_PROVIDER, FOREIGN, FUNCTION, HOST, PROVIDER, ProgramCx,
    mark, site,
};

/// A program whose [`FUNCTION`] returns the abstract error and has a `?` on a foreign one.
fn asking() -> ProgramCx {
    ProgramCx {
        marks: vec![mark(site(Some(HOST)), Some(FOREIGN))],
        returned: vec![(FUNCTION, ABSTRACT)],
        ..ProgramCx::default()
    }
}

/// The report on a `?` on a `source`, which is `declared` or not.
fn report(source: &str, declared: bool) -> QuestionMarkOnForeignError {
    QuestionMarkOnForeignError {
        source: format!("written {source}"),
        declared,
    }
}

// Property: the postcondition of `classify_question_mark_on_foreign_error`, over every combination
//   of its signs.
#[test]
fn a_question_mark_is_reported_only_with_each_of_its_signs() {
    for impl_did in [Some(HOST), Some(BY_HAND), None] {
        for in_closure in [false, true] {
            for error in [Some(FOREIGN), None] {
                for returned in [Some(ABSTRACT), Some("String"), None] {
                    let place = BodySite::<ProgramCx> {
                        in_closure,
                        ..site(impl_did)
                    };
                    let program = ProgramCx {
                        marks: vec![mark(place, error)],
                        returned: returned.map(|ty| (FUNCTION, ty)).into_iter().collect(),
                        ..ProgramCx::default()
                    };
                    let signs = (impl_did, in_closure, error, returned);
                    let expected = (signs == (Some(HOST), false, Some(FOREIGN), Some(ABSTRACT)))
                        .then(|| report(FOREIGN, false));
                    let found = program.classify_question_mark_on_foreign_error(CARET);
                    assert_eq!(found, expected, "{signs:?}");
                }
            }
        }
    }
}

// Property: of the `?`s at the caret, the first one in a function that returns a `Result` decides,
//   whether it is reported or not. One at another place does not count.
// Concern: one macro can write a `?` in a constant and in a method, and later ones could be read
//   when the first leaves the error.
// Handled: only a `?` whose function gives no error is passed over.
#[test]
fn the_first_question_mark_at_the_caret_decides() {
    let mut program = asking();
    let other = mark(site(Some(HOST)), Some("String"));
    program.marks.push(other);
    let first = |program: &ProgramCx| program.classify_question_mark_on_foreign_error(CARET);
    assert_eq!(first(&program), Some(report(FOREIGN, false)));
    program.marks.reverse();
    assert_eq!(first(&program), Some(report("String", false)));
    program.marks[0] = mark(site(Some(BY_HAND)), Some("String"));
    assert_eq!(first(&program), None);
    program.marks[0] = mark(site(Some(HOST)), None);
    assert_eq!(first(&program), None);
    let in_constant = BodySite::<ProgramCx> {
        function: "shop::PORT",
        ..site(Some(HOST))
    };
    program.marks = vec![
        mark(in_constant, Some("String")),
        mark(site(Some(HOST)), Some(FOREIGN)),
    ];
    assert_eq!(first(&program), Some(report(FOREIGN, false)));
    let found = program.classify_question_mark_on_foreign_error("another place");
    assert_eq!(found, None);
}

// Property: a source is declared exactly when a bound of the impl around the `?` raises that type.
#[test]
fn a_source_is_declared_by_a_bound_of_its_impl() {
    for (raised, declared) in [
        (vec![], false),
        (vec![(HOST, "String")], false),
        (vec![(BY_HAND, FOREIGN)], false),
        (vec![(HOST, FOREIGN)], true),
        (
            vec![(HOST, "String"), (HOST, FOREIGN), (HOST, FOREIGN)],
            true,
        ),
    ] {
        let program = ProgramCx {
            raised: raised.clone(),
            ..asking()
        };
        let found = program.classify_question_mark_on_foreign_error(CARET);
        assert_eq!(found, Some(report(FOREIGN, declared)), "{raised:?}");
    }
}

// Property: an error is the context's exactly when it is an associated type of the impl's context
//   by CGP's trait. The context is the type that the impl is for, or the argument of a provider's.
// Concern: the error of a second type parameter is abstract too.
// Handled: the type is compared with the context.
#[test]
fn the_context_error_is_that_of_the_impls_context() {
    let program = ProgramCx::default();
    let of_other = "<?Other as cgp::HasErrorType>::cgp::Error";
    let of_app = "<shop::App as cgp::HasErrorType>::cgp::Error";
    for (ty, impl_did, expected) in [
        (ABSTRACT, HOST, true),
        (ABSTRACT, PROVIDER, true),
        (ABSTRACT, CONCRETE_PROVIDER, false),
        (of_other, HOST, false),
        (of_other, PROVIDER, false),
        (of_app, HOST, false),
        (of_app, CONCRETE_PROVIDER, false),
        ("<?Self as own::HasErrorType>::own::Error", HOST, false),
        ("impl Error", HOST, false),
        ("?Error", HOST, false),
        (FOREIGN, HOST, false),
    ] {
        let found = program.is_context_error(ty, impl_did);
        assert_eq!(found, expected, "`{ty}` in {impl_did}");
    }
}
