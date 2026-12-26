//! The rustc phrasings of an associated type that its trait does not declare, and of a bound that
//! does not hold.
//!
//! A match on the first only makes a diagnostic a candidate.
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

/// The bound that an `E0277` ``the trait bound `App: HasName` is not satisfied`` message is about,
/// or `None` for any other message.
pub fn unmet_bound_in_text(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("the trait bound `")?;
    Some(rest.split_once("` is not satisfied")?.0)
}

/// The type and the trait of a ``required for `App` to implement `HasName` `` note, which names a
/// bound that fails since another one does, or `None` for any other message.
pub fn required_impl_in_text(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("required for `")?
        .strip_suffix('`')?
        .split_once("` to implement `")
}
