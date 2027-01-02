//! The two footer lines that rustc prints after its errors, as `print_error_count` writes them.

/// The lead of rustc's footer line that lists the explainable codes.
const EXPLAIN_LIST_LEAD: &str = "Some errors have detailed explanations:";

/// The lead of rustc's footer line that points at `rustc --explain` for a code.
const EXPLAIN_POINTER_LEAD: &str = "For more information about";

/// Whether a message is one of rustc's trailing "detailed explanations" footer lines: the
/// `Some errors have detailed explanations: E0277, E0599.` list or the
/// `For more information about …, try `rustc --explain E0277`.` pointer that `print_error_count`
/// emits last. The emitter rebuilds these from the errors that actually survived its suppressions
/// and merges, so it has to recognize them first.
pub fn is_explain_footer_text(text: &str) -> bool {
    is_explain_list_text(text) || text.starts_with(EXPLAIN_POINTER_LEAD)
}

/// Whether a message is the list form of the footer, `Some errors have detailed explanations: …`.
pub fn is_explain_list_text(text: &str) -> bool {
    text.starts_with(EXPLAIN_LIST_LEAD)
}

/// The list footer line for `codes`, as rustc writes it:
/// `Some errors have detailed explanations: E0277, E0599.`
pub fn explain_list_text(codes: &[String]) -> String {
    format!("{EXPLAIN_LIST_LEAD} {}.", codes.join(", "))
}

/// The pointer footer line for `code`, as rustc writes it: about "this error" when `code` is the
/// only explainable one, and about "an error" otherwise.
pub fn explain_pointer_text(code: &str, only: bool) -> String {
    let subject = if only { "this error" } else { "an error" };
    format!("{EXPLAIN_POINTER_LEAD} {subject}, try `rustc --explain {code}`.")
}

/// The `rustc --explain` codes an [`is_explain_footer_text`] line names: every code of the list
/// form, or the single code of the pointer form.
///
/// A footer line always names at least one code, so an empty result means the *parse* failed (a
/// rewording upstream), not that the line names nothing. The caller keys on that to leave the
/// footer alone rather than rebuild it from nothing, since rebuilding would silently delete output.
pub fn explain_footer_codes(text: &str) -> Vec<String> {
    if let Some(list) = text.strip_prefix(EXPLAIN_LIST_LEAD) {
        return list
            .trim()
            .trim_end_matches('.')
            .split(',')
            .map(|code| code.trim().to_owned())
            .filter(|code| !code.is_empty())
            .collect();
    }
    text.split_once("--explain ")
        .map(|(_, rest)| {
            rest.trim_start_matches(['`', ' '])
                .trim_end_matches(['.', '`', ' '])
                .to_owned()
        })
        .filter(|code| !code.is_empty())
        .into_iter()
        .collect()
}
