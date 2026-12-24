//! The rustc phrasing of an associated type that its trait does not declare.
//!
//! Each match only makes a diagnostic a candidate. The driver still confirms the mistake before it
//! rewrites or drops anything.

/// The associated type and the trait an `E0576`
/// ``cannot find associated type `Name` in trait `Trait` `` message names, or `None` for any other
/// message.
pub fn unresolved_assoc_type(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("cannot find associated type `")?
        .strip_suffix('`')?
        .split_once("` in trait `")
}
