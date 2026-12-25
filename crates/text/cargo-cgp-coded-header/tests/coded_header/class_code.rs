//! Tests for telling a class's code from the other codes.

use cargo_cgp_coded_header::carries_class_code;

// Property: a headline carries a class's code exactly when it opens with a bracketed CGP code below
//   `CGP-E100` (`carries_class_code`'s doc).
#[test]
fn only_a_leading_code_below_100_is_a_class_code() {
    for (headline, expected) in [
        (
            "[CGP-E001] the consumer trait `CanGreet` is not implemented",
            true,
        ),
        (
            "[CGP-E083] the log field `token` has the type `Token`, which is not a `LogValue`",
            true,
        ),
        // A step of a chain, and a root cause.
        ("[CGP-E101] consumer trait impl `CanGreet`", false),
        ("[CGP-E110] missing field `name` on `App`", false),
        // rustc's own headlines, also when one quotes a class's code.
        ("the trait bound `f64: Eq` is not satisfied", false),
        ("[E0277] the trait bound `f64: Eq` is not satisfied", false),
        ("root cause: [CGP-E001] and more", false),
    ] {
        assert_eq!(carries_class_code(headline), expected, "{headline:?}");
    }
}
