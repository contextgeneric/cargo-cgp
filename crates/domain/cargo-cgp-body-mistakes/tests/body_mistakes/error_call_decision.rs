//! Tests for the decisions on a call that raises or wraps an error, over a program given as lists.

use cargo_cgp_body_mistakes::ErrorCallKind::{
    UntypedRaise as Raise, UntypedRaiseAndWrap as RaiseAndWrap, Wrap,
};
use cargo_cgp_body_mistakes::{
    BodySite, ClassifyUntypedRaise as _, ClassifyWrapForeignError as _, HostErrorCallAt as _,
    UntypedRaise, WrapForeignError,
};

use crate::body_mistakes::body_cx::{
    ABSTRACT, BY_HAND, CARET, FOREIGN, HOST, ProgramCx, call, site,
};

/// The number of the call of `kind` that the caret is about.
fn found(program: &ProgramCx, kind: cargo_cgp_body_mistakes::ErrorCallKind) -> Option<usize> {
    program
        .host_error_call_at(CARET, &[kind])
        .map(|call| call.call)
}

// Property: the shortest call of the kind counts, and of several with one length the first, in
//   whatever order they are listed.
// Concern: in a chain, the call for one magic method lies inside that for the next, and a wrap can
//   be shorter than the raise that the caret is about.
// Handled: the length is compared among the calls of the kind alone.
#[test]
fn the_shortest_call_of_the_kind_counts() {
    let host = || site(Some(HOST));
    let mut program = ProgramCx {
        calls: vec![
            call(1, Raise, 30, host()),
            call(2, Raise, 12, host()),
            call(3, Raise, 12, host()),
            call(4, Wrap, 5, host()),
            call(5, Wrap, 9, host()),
        ],
        ..ProgramCx::default()
    };
    assert_eq!(found(&program, Raise), Some(2));
    assert_eq!(found(&program, Wrap), Some(4));
    let both = program.host_error_call_at(CARET, &[Raise, Wrap]);
    assert_eq!(both.map(|call| call.call), Some(4));
    program.calls.reverse();
    assert_eq!(found(&program, Raise), Some(3));
    assert_eq!(found(&program, Wrap), Some(4));
    assert!(
        program
            .host_error_call_at("another place", &[Raise])
            .is_none()
    );
}

// Property: the call that counts has to stand in the impl of a definition, and no other call takes
//   its place when it does not.
#[test]
fn a_call_outside_a_definition_ends_the_search() {
    for impl_did in [Some(BY_HAND), None] {
        let program = ProgramCx {
            calls: vec![
                call(1, Raise, 30, site(Some(HOST))),
                call(2, Raise, 12, site(impl_did)),
            ],
            matched: vec![(1, FOREIGN), (2, FOREIGN)],
            ..ProgramCx::default()
        };
        assert_eq!(found(&program, Raise), None, "{impl_did:?}");
        assert_eq!(program.classify_untyped_raise(CARET), None);
    }
}

// Property: an untyped raise names its function, also through a closure, and the source when it can
//   be read, whatever type that is.
#[test]
fn an_untyped_raise_names_its_function_and_its_source() {
    for in_closure in [false, true] {
        for (source, written) in [
            (Some(FOREIGN), Some("written ParseIntError")),
            (Some("?Source"), Some("written ?Source")),
            (None, None),
        ] {
            let place = BodySite::<ProgramCx> {
                in_closure,
                ..site(Some(HOST))
            };
            let program = ProgramCx {
                calls: vec![call(1, Raise, 12, place)],
                matched: source.map(|source| (1, source)).into_iter().collect(),
                ..ProgramCx::default()
            };
            let expected = UntypedRaise {
                function: "parse_port".to_owned(),
                source: written.map(str::to_owned),
                wraps: false,
            };
            assert_eq!(program.classify_untyped_raise(CARET), Some(expected));
            assert_eq!(program.classify_wrap_foreign_error(CARET), None);
        }
    }
}

// Property: an untyped raise that is wrapped at once is reported as such, also beside the wrap that
//   takes it, and the shortest of the raises of both kinds counts.
#[test]
fn a_wrapped_raise_is_reported_as_one() {
    let host = || site(Some(HOST));
    let mut program = ProgramCx {
        calls: vec![call(1, Wrap, 5, host()), call(2, RaiseAndWrap, 9, host())],
        matched: vec![(2, FOREIGN)],
        ..ProgramCx::default()
    };
    let wraps = |program: &ProgramCx| {
        let found = program.classify_untyped_raise(CARET);
        found.map(|raise| (raise.wraps, raise.source.is_some()))
    };
    assert_eq!(wraps(&program), Some((true, true)));
    program.calls.push(call(3, Raise, 7, host()));
    assert_eq!(wraps(&program), Some((false, false)));
}

// Property: a wrap is reported when the error of its `Result` can be read and is not the context's.
// Concern: a mismatch on a `Result` that holds the context's error already is about something else,
//   and no fixture reaches it.
// Handled: the decision leaves the error.
#[test]
fn a_wrap_is_reported_on_a_foreign_error_alone() {
    for (source, written) in [
        (Some(FOREIGN), Some("written ParseIntError")),
        (Some("?Source"), Some("written ?Source")),
        (
            Some("<?Other as cgp::HasErrorType>::cgp::Error"),
            Some("written <?Other as cgp::HasErrorType>::cgp::Error"),
        ),
        (Some(ABSTRACT), None),
        (None, None),
    ] {
        let program = ProgramCx {
            calls: vec![call(1, Wrap, 12, site(Some(HOST)))],
            matched: source.map(|source| (1, source)).into_iter().collect(),
            ..ProgramCx::default()
        };
        let expected = written.map(|source| WrapForeignError {
            source: source.to_owned(),
        });
        let found = program.classify_wrap_foreign_error(CARET);
        assert_eq!(found, expected, "{source:?}");
        assert_eq!(program.classify_untyped_raise(CARET), None);
    }
}
