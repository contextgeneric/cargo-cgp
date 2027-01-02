//! Tests for the footer lines, over rustc's own wordings.

use cargo_cgp_explain_footer::{
    explain_footer_codes, explain_list_text, explain_pointer_text, is_explain_footer_text,
    is_explain_list_text,
};

// Property: `is_explain_footer_text` holds for both footer forms and not for a note that mentions
//   an error (its doc).
#[test]
fn recognizes_the_explain_footer_lines() {
    assert!(is_explain_footer_text(
        "Some errors have detailed explanations: E0277, E0599."
    ));
    assert!(is_explain_footer_text(
        "For more information about this error, try `rustc --explain E0277`."
    ));
    assert!(is_explain_footer_text(
        "For more information about an error, try `rustc --explain E0271`."
    ));
    // A note that merely mentions an error is not the footer.
    assert!(!is_explain_footer_text(
        "note: required for `App` to implement `CanGreet`"
    ));
}

// Property: `explain_footer_codes` returns every code of the list form and the single code of the
//   pointer form, in order (its doc).
#[test]
fn reads_the_codes_a_footer_line_names() {
    assert_eq!(
        explain_footer_codes("Some errors have detailed explanations: E0277, E0599."),
        vec!["E0277", "E0599"]
    );
    assert_eq!(
        explain_footer_codes("For more information about this error, try `rustc --explain E0277`."),
        vec!["E0277"]
    );
    assert_eq!(
        explain_footer_codes("Some errors have detailed explanations: E0271."),
        vec!["E0271"]
    );
}

/// The guard the rebuild keys on: a footer always names a code, so parsing none means the wording
/// moved. The emitter leaves such a footer alone rather than rebuilding it out of existence.
// Property: a footer line whose wording moved yields no codes, the signal the rebuild keys on to
//   leave the footer alone (`explain_footer_codes`'s doc).
#[test]
fn yields_no_codes_when_the_wording_moved() {
    assert!(explain_footer_codes("Some errors have detailed explanations:").is_empty());
    assert!(
        explain_footer_codes("For more information about this error, see the manual.").is_empty()
    );
}

// Property: `is_explain_list_text` holds for the list footer line and not for the pointer line
//   (its doc).
#[test]
fn tells_the_list_footer_line_from_the_pointer_line() {
    assert!(is_explain_list_text(
        "Some errors have detailed explanations: E0277, E0599."
    ));
    assert!(!is_explain_list_text(
        "For more information about an error, try `rustc --explain E0277`."
    ));
}

// Property: the footer lines the writers build are rustc's own text, as `print_error_count` in
//   `rustc_errors` formats them, and for all codes the reader returns what the writer was given.
#[test]
fn writes_the_footer_lines_as_rustc_does_and_reads_them_back() {
    let codes = vec!["E0277".to_owned(), "E0599".to_owned()];
    let list = explain_list_text(&codes);
    assert_eq!(
        list,
        "Some errors have detailed explanations: E0277, E0599."
    );
    assert!(is_explain_footer_text(&list));
    assert_eq!(explain_footer_codes(&list), codes);

    let only = explain_pointer_text("E0277", true);
    assert_eq!(
        only,
        "For more information about this error, try `rustc --explain E0277`."
    );
    assert_eq!(explain_footer_codes(&only), vec!["E0277"]);

    let first = explain_pointer_text("E0277", false);
    assert_eq!(
        first,
        "For more information about an error, try `rustc --explain E0277`."
    );
    assert_eq!(explain_footer_codes(&first), vec!["E0277"]);
}
