//! Tests for the footer rewritten for the errors that are still shown.

use cargo_cgp_explain_footer::rebuild_footer;

const LIST: &str = "Some errors have detailed explanations: E0277, E0308, E0599.";
const POINTER: &str = "For more information about an error, try `rustc --explain E0277`.";

/// The lines that are left of rustc's two-line footer once only the codes `shown` are.
fn left(shown: &[&str]) -> Vec<String> {
    let rebuilt = rebuild_footer(&[LIST, POINTER], |code| shown.contains(&code))
        .expect("the footer names codes");
    assert_eq!(rebuilt.len(), 2, "one entry for each line");
    rebuilt.into_iter().flatten().collect()
}

// Property: for all sets of shown codes, the footer names the codes of rustc's footer that are
//   shown, in the footer's order: in both lines for two or more, in the pointer line alone, and in
//   the words for one error, for one, and in no line for none.
#[test]
fn the_footer_names_only_the_shown_codes() {
    assert_eq!(left(&["E0599", "E0308", "E0277"]), [LIST, POINTER]);
    assert_eq!(
        left(&["E0599", "E0308"]),
        [
            "Some errors have detailed explanations: E0308, E0599.",
            "For more information about an error, try `rustc --explain E0308`.",
        ]
    );
    assert_eq!(
        left(&["E0599"]),
        ["For more information about this error, try `rustc --explain E0599`."]
    );
    assert!(left(&[]).is_empty());
    // A shown code that rustc's footer leaves out has no explanation to point at.
    assert!(left(&["E0000"]).is_empty());
}

// Property: a footer of the pointer line alone, as rustc writes it for one code, stays as it is
//   while its code is shown, and goes with it.
#[test]
fn a_pointer_line_alone_follows_its_code() {
    let pointer = "For more information about this error, try `rustc --explain E0277`.";
    assert_eq!(
        rebuild_footer(&[pointer], |code| code == "E0277"),
        Some(vec![Some(pointer.to_owned())])
    );
    assert_eq!(rebuild_footer(&[pointer], |_| false), Some(vec![None]));
}

// Property: a footer that names no code the crate can read is left to the caller as rustc wrote it,
//   whatever is shown, and so is an empty one (`rebuild_footer`'s doc).
#[test]
fn a_footer_without_a_readable_code_is_not_rewritten() {
    let reworded = "For more information about an error, see the error index.";
    assert_eq!(rebuild_footer(&[reworded], |_| true), None);
    assert_eq!(rebuild_footer(&[], |_| true), None);
}
