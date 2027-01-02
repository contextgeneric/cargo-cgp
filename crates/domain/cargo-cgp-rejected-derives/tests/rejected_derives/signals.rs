//! The phrasing of the derive's own error on a variant that it rejects.

use cargo_cgp_rejected_derives::is_rejected_variant_text;

// Property: `is_rejected_variant_text` holds for `#[derive(CgpData)]`'s rejection of a variant, in
//   both of its shapes, and not for a message that only starts like one (its doc).
// Concern: the signal pins `cgp`'s own message, so a rewording there would silently stop the drop
//   of the derive's follow-on; these are the two messages `cgp`'s `variant_shape_message` gives.
#[test]
fn rejected_variant_signal_matches_the_derives_two_shapes() {
    assert!(is_rejected_variant_text(
        "the variant `Rect` holds named fields, but a variant holds one unnamed field or none; move the fields into a payload struct, as `Rect(Rect)`"
    ));
    assert!(is_rejected_variant_text(
        "the variant `Rect` holds 2 unnamed fields, but a variant holds one unnamed field or none; move the fields into a payload struct, as `Rect(Rect)`"
    ));
    assert!(!is_rejected_variant_text(
        "the variant `Rect` holds named fields"
    ));
}
