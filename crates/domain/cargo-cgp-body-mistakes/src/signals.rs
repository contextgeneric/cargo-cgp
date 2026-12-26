//! The rustc phrasings of the errors that a mistake in a rewritten body gives.
//!
//! Each match only makes a diagnostic a candidate. The stage's decision still confirms the mistake
//! before the diagnostic is reworded.

use cargo_cgp_item_names::{LOG_VALUE_TRAIT, RAISE_TRAITS};
use cargo_cgp_signals::unmet_bound_in_text;

/// Whether a message is the `E0277` of a `?` whose error has no `From` conversion into the
/// function's error type, as "`?` couldn't convert the error to `<__Context__ as
/// HasErrorType>::Error`". Its body-mistake stage then looks for the `?` at the caret.
pub fn is_question_mark_conversion_text(text: &str) -> bool {
    text.starts_with("`?` couldn't convert the error to ")
}

/// Whether a message is the `E0277` of a raise trait bound whose source type is still unknown, as
/// "the trait bound `__Context__: CanRaiseErrorWithContext<_>` is not satisfied", which an untyped
/// `.raise_error()` without a declared source gives. Its body-mistake stage then looks for the
/// call at the caret.
pub fn is_untyped_raise_bound_text(text: &str) -> bool {
    text.starts_with("the trait bound `")
        && text.ends_with("` is not satisfied")
        && RAISE_TRAITS
            .iter()
            .any(|name| text.contains(&format!("{name}<_>`")))
}

/// The type that an `E0277` on an unmet `LogValue` bound is about, such as `User` in "the trait
/// bound `User: LogValue` is not satisfied", or "… is not satisfied in `User`" for a field held by
/// value. `None` for any other message. The body-mistake stage then looks for the log call at the
/// caret.
pub fn unlogged_type_in_text(text: &str) -> Option<&str> {
    let (ty, trait_path) = unmet_bound_in_text(text)?.rsplit_once(": ")?;
    let name = trait_path.rsplit("::").next();
    (name == Some(LOG_VALUE_TRAIT)).then_some(ty)
}
