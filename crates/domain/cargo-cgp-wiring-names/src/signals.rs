//! The rustc phrasings about an unresolved name that only the reports on a wiring name read.
//!
//! `unresolved_module_type_in_text` only makes a diagnostic a candidate, and the pass over the
//! buffer then reads its place in the wiring. `is_missing_generics_text` and
//! `is_unmarked_provider_text` admit an error on a header before the header's component is
//! compared. `is_statement_guard_text` tells the error on a wrong key of a `type` statement from
//! the others at that place. `is_missing_type_parameter_help_text` finds the advice to drop from a
//! report that is already confirmed.

use cargo_cgp_item_names::{IS_PROVIDER_FOR_TRAIT, NOT_A_TYPE_KEY_TEXT};

/// Whether a message is rustc's "you might be missing a type parameter" suggestion, which an
/// unresolved name gets when it could be a generic parameter of the item around it. A wiring
/// entry's key or value is the argument of a generated impl, which has no generics to add the name
/// to, so on a type written in an entry's `@`-path the suggestion is wrong.
pub fn is_missing_type_parameter_help_text(text: &str) -> bool {
    text.starts_with("you might be missing a type parameter")
}

/// The type and the module an `E0425` ``cannot find type `Name` in module `path` `` message names,
/// the form rustc gives a qualified path whose module lacks the type, or `None` for any other
/// message. The root module of another crate reads as ``in crate `name` ``.
pub fn unresolved_module_type_in_text(text: &str) -> Option<(&str, &str)> {
    let names = text.strip_prefix("cannot find type `")?.strip_suffix('`')?;
    names
        .split_once("` in module `")
        .or_else(|| names.split_once("` in crate `"))
}

/// Whether `text` is rustc's `E0107` on the struct `name` without the arguments that it takes.
pub fn is_missing_generics_text(text: &str, name: &str) -> bool {
    text == format!("missing generics for struct `{name}`")
}

/// Whether `text` is rustc's `E0277` on a provider without an `IsProviderFor` impl for a component,
/// ``the trait bound `P: IsProviderFor<…>` is not satisfied``.
pub fn is_unmarked_provider_text(text: &str) -> bool {
    text.strip_prefix("the trait bound `")
        .and_then(|bound| bound.split_once(": "))
        .is_some_and(|(_, bound)| bound.starts_with(&format!("{IS_PROVIDER_FOR_TRAIT}<")))
}

/// Whether `text` is the message that CGP gives the bound of a `type` statement, on a type that is
/// not the key of an abstract type.
pub fn is_statement_guard_text(text: &str) -> bool {
    text.strip_suffix(NOT_A_TYPE_KEY_TEXT)
        .is_some_and(|ty| ty.starts_with('`') && ty.ends_with('`'))
}
