//! The rustc phrasings of an unmet `Copy` bound and of the function that asks for it.
//!
//! The matches only make a diagnostic a candidate. The decision still confirms the mistake before
//! anything is rewritten.

/// Whether a message is an unmet `Copy` bound's `E0277`, as "the trait bound `String: Copy` is not
/// satisfied". For a type inside a tuple, rustc also names the tuple at the end, as "is not
/// satisfied in `(String, u8)`". A getter macro's `copy_value` call fails with this message, so the
/// getter stage walks the crate's bodies only for such a diagnostic.
pub fn is_copy_bound_text(text: &str) -> bool {
    text.strip_prefix("the trait bound `")
        .and_then(|rest| rest.split_once("` is not satisfied"))
        .is_some_and(|(bound, end)| {
            bound.ends_with(": Copy") && (end.is_empty() || end.starts_with(" in `"))
        })
}

/// Whether a note names a function `copy_value` as the one whose bound is not met, as "required by
/// a bound in `copy_value`". rustc writes the function's path before the name where the name alone
/// is not unique in the program.
///
/// At a getter macro's attribute, an unmet `Copy` bound can also come from a type in a signature,
/// as `Limits<T>` with a `struct Limits<T: Copy>`. Its note names `Limits`.
pub fn is_copy_value_note_text(text: &str) -> bool {
    text.strip_prefix("required by a bound in `")
        .and_then(|rest| rest.strip_suffix('`'))
        .is_some_and(|path| path == "copy_value" || path.ends_with("::copy_value"))
}
