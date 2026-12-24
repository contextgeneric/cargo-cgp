//! The rustc phrasing of an unmet `Copy` bound.
//!
//! Each match only makes a diagnostic a candidate. The driver still confirms the mistake before it
//! rewrites or drops anything.

/// Whether a message is an unmet `Copy` bound's `E0277`, as "the trait bound `String: Copy` is not
/// satisfied". A getter macro's `copy_value` call fails with this message, so the getter stage
/// walks the crate's bodies only for such a diagnostic.
pub fn is_copy_bound_text(text: &str) -> bool {
    text.starts_with("the trait bound `") && text.ends_with(": Copy` is not satisfied")
}
