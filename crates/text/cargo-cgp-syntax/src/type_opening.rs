//! Matching a generic type's name with the `<` that opens its arguments. The text passes find CGP's
//! encodings in a message this way.

/// Where a type's name may start in a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameStart {
    /// Anywhere, so the end of a longer name counts too: `Cons<` is found in `PathCons<`.
    Anywhere,
    /// Only where the character before it cannot be part of a name.
    Alone,
}

/// The byte offset of the first `name` in `text` that a `<` follows directly and that starts where
/// `start` allows.
///
/// Precondition: `name` is not empty.
pub fn find_opening(text: &str, name: &str, start: NameStart) -> Option<usize> {
    text.match_indices(name)
        .map(|(index, _)| index)
        .find(|&index| {
            let stands_alone = !text[..index].ends_with(is_name_char);
            after_opening(&text[index..], name).is_some()
                && (start == NameStart::Anywhere || stands_alone)
        })
}

/// The text after `name` and its `<`, or `None` when `text` does not start with the two.
pub fn after_opening<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.strip_prefix(name)?.strip_prefix('<')
}

/// The length in bytes of `name` with its `<`.
pub fn opening_len(name: &str) -> usize {
    name.len() + '<'.len_utf8()
}

/// Whether `c` can be part of a Rust name.
fn is_name_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}
