//! The phrasings of rustc that the stages on a module's type read.

/// The two types that the note of an `E0308` sets against each other, the expected one first:
///
/// ```text
/// expected associated type `<__Context__ as HasShapeTypes>::Label`
///               found enum `__Label<<__Context__ as HasNameType>::Name>`
/// ```
///
/// `None` for any other text. A part that both types share can read `_` in both.
pub fn compared_types_in_text(text: &str) -> Option<(&str, &str)> {
    let (expected, found) = text.split_once('\n')?;
    let expected = expected.trim_start().strip_prefix("expected")?;
    let found = found.trim_start().strip_prefix("found")?;
    Some((first_quoted(expected)?, first_quoted(found)?))
}

/// The text between the first two backticks of `line`.
fn first_quoted(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once('`')?;
    Some(rest.split_once('`')?.0)
}
