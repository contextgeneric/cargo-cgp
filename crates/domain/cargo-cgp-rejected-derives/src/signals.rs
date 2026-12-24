//! The phrasing of `#[derive(CgpData)]`'s own error on a variant that it rejects.
//!
//! The match only makes the derive's error known. The driver still confirms what a later failure
//! follows from before it drops that failure.

/// Whether a main message is `#[derive(CgpData)]`'s rejection of a variant with named fields or
/// several unnamed fields: "the variant `Rect` holds named fields, but a variant holds one unnamed
/// field or none; …". It routes the derive's error to the record of rejected variants; the driver
/// still confirms the variant's shape and the enum's missing `HasFields` before a follow-on error
/// is dropped.
pub fn is_rejected_variant_text(text: &str) -> bool {
    text.contains("but a variant holds one unnamed field or none")
}
