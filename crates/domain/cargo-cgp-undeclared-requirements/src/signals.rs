//! The rustc phrasings of an associated type that its trait does not declare, of a bound on the
//! generated context, of a bound that fails since another one does, and of a type that is not
//! well-formed.
//!
//! A match on the first only makes a diagnostic a candidate.
//! [`ClassifyUseTypeMisspelling`](crate::ClassifyUseTypeMisspelling) still has to confirm the
//! mistake before the tool replaces the compiler's help.

use cargo_cgp_item_names::CGP_IMPL_CONTEXT_PARAM;

/// The associated type and the trait an `E0576`
/// ``cannot find associated type `Name` in trait `Trait` `` message names, or `None` for any other
/// message.
pub fn unresolved_assoc_type_in_text(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("cannot find associated type `")?
        .strip_suffix('`')?
        .split_once("` in trait `")
}

/// Whether `text` quotes a bound on the generated context itself, `__Context__: HasName`, or
/// `for<'b> __Context__: CanBorrow<'b>` for one over every lifetime.
pub fn names_context_bound_text(text: &str) -> bool {
    text.split('`').skip(1).step_by(2).any(|quoted| {
        without_binder(quoted)
            .strip_prefix(CGP_IMPL_CONTEXT_PARAM)
            .is_some_and(|rest| rest.starts_with(": "))
    })
}

/// `bound` without the `for<'a, 'b>` that it starts with, if any.
fn without_binder(bound: &str) -> &str {
    let after_binder = bound
        .strip_prefix("for<")
        .and_then(|rest| rest.split_once("> "));
    after_binder.map_or(bound, |(_, rest)| rest)
}

/// The type and the trait of a ``required for `App` to implement `HasName` `` note, which names a
/// bound that fails since another one does, or `None` for any other message.
pub fn required_impl_in_text(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("required for `")?
        .strip_suffix('`')?
        .split_once("` to implement `")
}

/// The type of a ``the type `Option<App>` is not well-formed`` message, or of the label
/// ``impl has extra requirement `Option<App> well-formed` `` of an `E0276`, or `None` for any other
/// text.
pub fn ill_formed_type_in_text(text: &str) -> Option<&str> {
    let of_message = text
        .strip_prefix("the type `")
        .and_then(|rest| rest.strip_suffix("` is not well-formed"));
    of_message.or_else(|| {
        text.strip_prefix("impl has extra requirement `")?
            .strip_suffix(" well-formed`")
    })
}

/// Whether `text` says that a type with the generated context in it is not well-formed.
pub fn names_ill_formed_context_type_text(text: &str) -> bool {
    ill_formed_type_in_text(text).is_some_and(|ty| ty.contains(CGP_IMPL_CONTEXT_PARAM))
}
