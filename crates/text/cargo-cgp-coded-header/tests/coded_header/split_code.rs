//! Tests for taking a coded headline apart.

use cargo_cgp_coded_header::split_code;

// Property: for all codes `c` that start with `CGP-E` and hold no `] `, and all sentences `s`,
//   `split_code("[c] s") == Some((c, s))`, whatever `s` holds.
#[test]
fn a_coded_headline_splits_at_the_end_of_its_code() {
    assert_eq!(
        split_code("[CGP-E001] `App` cannot implement `CanGreet`"),
        Some(("CGP-E001", "`App` cannot implement `CanGreet`"))
    );
    // A bracket in the sentence is the sentence's own.
    assert_eq!(
        split_code("[CGP-E117] the trait bound `[u8] : Eq` is not satisfied"),
        Some(("CGP-E117", "the trait bound `[u8] : Eq` is not satisfied"))
    );
}

// Property: a headline that does not open with a bracketed CGP code gives `None`, also when it
//   holds one further on.
#[test]
fn a_headline_without_a_leading_code_does_not_split() {
    for headline in [
        "the trait bound `f64: Eq` is not satisfied",
        "[E0277] the trait bound `f64: Eq` is not satisfied",
        "[CGP-E001]",
        "error: [CGP-E001] `App` cannot implement `CanGreet`",
        "",
    ] {
        assert_eq!(split_code(headline), None, "{headline:?}");
    }
}
