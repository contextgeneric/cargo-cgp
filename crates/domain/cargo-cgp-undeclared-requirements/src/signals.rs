//! The rustc phrasing of an associated type that its trait does not declare.
//!
//! The match only makes a diagnostic a candidate.
//! [`ClassifyUseTypeMisspelling`](crate::ClassifyUseTypeMisspelling) still has to confirm the
//! mistake before the tool replaces the compiler's help.

/// The associated type and the trait an `E0576`
/// ``cannot find associated type `Name` in trait `Trait` `` message names, or `None` for any other
/// message.
pub fn unresolved_assoc_type_in_text(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("cannot find associated type `")?
        .strip_suffix('`')?
        .split_once("` in trait `")
}
