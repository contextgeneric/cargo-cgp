//! The phrasing of `#[derive(CgpData)]`'s own error on a variant that it rejects.
//!
//! The match only makes the derive's error known. What a later failure follows from is still
//! confirmed before that failure is dropped.

/// Whether a main message is `#[derive(CgpData)]`'s rejection of a variant with named fields or
/// several unnamed fields: "the variant `Rect` holds named fields, but a variant holds one unnamed
/// field or none; …". The place of such an error is recorded. A later failure is dropped only when
/// each of its causes is a data trait that an enum with a variant there lacks.
pub fn is_rejected_variant_text(text: &str) -> bool {
    text.contains("but a variant holds one unnamed field or none")
}
