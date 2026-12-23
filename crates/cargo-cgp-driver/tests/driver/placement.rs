//! Tests for where a finished diagnostic goes in the buffer.

use cargo_cgp_driver::emitter::{Placement, placement};

/// The coded headline of a declined failure.
fn headers() -> Vec<String> {
    vec!["[CGP-E001] the consumer trait `CanGreet` is not implemented".to_owned()]
}

// Property: a diagnostic that nothing marks is emitted as it stands.
#[test]
fn an_unmarked_diagnostic_is_plain() {
    assert_eq!(placement::<()>(None, false, Vec::new()), Placement::Plain);
}

// Property: a declined failure waits for a resolved one that recorded its headlines.
#[test]
fn a_declined_failure_with_a_headline_is_pending() {
    assert_eq!(
        placement::<()>(None, false, headers()),
        Placement::PendingDeclined { headers: headers() }
    );
}

// Property: a `?`-operator error is a cascade candidate, with a coded headline or without one.
#[test]
fn a_question_mark_error_is_a_cascade_candidate() {
    for headers in [Vec::new(), headers()] {
        assert_eq!(
            placement::<()>(None, true, headers),
            Placement::PendingCascade
        );
    }
}

// Property: a resolved failure stays one whatever else holds.
#[test]
fn a_resolved_failure_stays_one() {
    for is_cascade in [false, true] {
        for headers in [Vec::new(), headers()] {
            assert_eq!(
                placement(Some("the failure"), is_cascade, headers),
                Placement::Resolved("the failure")
            );
        }
    }
}
