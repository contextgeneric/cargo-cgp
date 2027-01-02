//! Tests for what the messages of an `E0119` say of its type.

use cargo_cgp_dispatch_overlaps::is_open_conflict_text;

// Property: exactly the two notes of rustc's on an impl that another crate may add are open.
#[test]
fn a_note_on_another_crates_impl_is_open() {
    for (text, expected) in [
        (
            "upstream crates may add a new impl of trait `cgp::macro_prelude::HasFields` for type \
             `f64` in future versions",
            true,
        ),
        (
            "downstream crates may implement trait `cgp::macro_prelude::HasFields` for type `&_`",
            true,
        ),
        (
            "conflicting implementations of trait `HasArea` for type `f64`",
            false,
        ),
        ("conflicting implementation in crate `up`:", false),
        ("first implementation here", false),
    ] {
        assert_eq!(is_open_conflict_text(text), expected, "{text}");
    }
}
