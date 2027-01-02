//! The footer for the errors that are still shown.

use crate::footer::{
    explain_footer_codes, explain_list_text, explain_pointer_text, is_explain_list_text,
};

/// The footer `lines` rewritten to name only the codes that `is_shown` accepts, in the order the
/// footer names them: for each line its new text, or `None` for a line that goes. The list line
/// stays for two codes or more, and the pointer line for one or more.
///
/// The result is `None` as a whole when no line names a code. A footer always names one, so rustc
/// has reworded it, and the caller leaves it as written, since a stale footer is a smaller fault
/// than a missing one.
///
/// Precondition: each line is one that
/// [`is_explain_footer_text`](crate::is_explain_footer_text) accepts.
/// Postcondition: a footer that is rewritten has one entry for each of `lines`, in their order.
pub fn rebuild_footer(
    lines: &[&str],
    is_shown: impl Fn(&str) -> bool,
) -> Option<Vec<Option<String>>> {
    // The list line carries every code and the pointer line only the first, so their union is the
    // whole set.
    let mut named: Vec<String> = Vec::new();
    for code in lines.iter().flat_map(|line| explain_footer_codes(line)) {
        if !named.contains(&code) {
            named.push(code);
        }
    }
    if named.is_empty() {
        return None;
    }
    let kept: Vec<String> = named.into_iter().filter(|code| is_shown(code)).collect();
    let rebuilt = lines
        .iter()
        .map(|line| match kept.as_slice() {
            [] => None,
            // With one code, the pointer line carries it alone.
            [_] if is_explain_list_text(line) => None,
            [only] => Some(explain_pointer_text(only, true)),
            _ if is_explain_list_text(line) => Some(explain_list_text(&kept)),
            [first, ..] => Some(explain_pointer_text(first, false)),
        })
        .collect();
    Some(rebuilt)
}
