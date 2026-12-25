//! `place_of` and `last_place_of`: the place that each finds, and when a call fails.

use cargo_cgp_rustc_testing::{last_place_of, place_of, with_tcx};

/// A program with one `Second`, and with several `pub`.
const SOURCE: &str = "pub trait First {}\npub trait Second {}\n";

// Property: the place holds the text that was asked for.
#[test]
fn the_place_holds_the_text() {
    with_tcx(SOURCE, |tcx| {
        for text in ["pub trait First", "Second", "{}\npub"] {
            let place = place_of(tcx, SOURCE, text);
            let found = tcx.sess.source_map().span_to_snippet(place);
            assert_eq!(found.as_deref(), Ok(text));
        }
    });
}

// Concern: a text that stands twice could give the place of the wrong one unseen.
// Handled: the call panics unless the source holds the text once.
#[test]
#[should_panic(expected = "the source holds one `pub`")]
fn a_text_that_stands_twice_fails_the_test() {
    with_tcx(SOURCE, |tcx| {
        place_of(tcx, SOURCE, "pub");
    });
}

// Property: the last place holds the text, and nothing after it does.
#[test]
fn the_last_place_is_after_the_others() {
    with_tcx(SOURCE, |tcx| {
        let once = place_of(tcx, SOURCE, "pub trait Second");
        assert_eq!(last_place_of(tcx, SOURCE, "pub trait Second"), once);
        assert_eq!(last_place_of(tcx, SOURCE, "pub").lo(), once.lo());
    });
}

// Concern: the root module of a program starts at its first item, so a place that is counted from
//   there is too far on in a source that opens with an empty line.
// Handled: a place is counted from the start of the file.
#[test]
fn a_place_is_right_after_leading_white_space() {
    let source = "\n\n    pub trait Late {}";
    with_tcx(source, |tcx| {
        let place = place_of(tcx, source, "Late");
        let text = tcx.sess.source_map().span_to_snippet(place);
        assert_eq!(text.as_deref(), Ok("Late"));
    });
}
