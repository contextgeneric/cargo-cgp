//! Matching a generic type's name with the `<` that opens its arguments. The text passes find CGP's
//! encodings in a message this way.

/// The byte offset of the first `name` in `text` that a `<` follows directly and that stands alone:
/// the character before it cannot be part of a name, so `Cons<` is not found in `PathCons<`.
pub fn find_opening(text: &str, name: &str) -> Option<usize> {
    text.match_indices('<')
        .filter_map(|(bracket, _)| text[..bracket].strip_suffix(name))
        .find(|before| !before.ends_with(is_name_char))
        .map(str::len)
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
