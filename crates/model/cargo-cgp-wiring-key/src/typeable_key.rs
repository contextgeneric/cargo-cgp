//! Whether a rendered wiring key can be pasted as an entry.

/// Whether a wiring key reads as an entry the reader can paste. The key is the compiler's rendering
/// of its type, resugared only when the message is post-processed, and the compiler erases every
/// lifetime in it: a reference reads `&u64` and a lifetime argument `'_`, where the entry has to
/// name the lifetime (`<'a> @ItemEncoderComponent.&'a u64`). A `'_'` is a character of a `Symbol!`
/// spelled out, not a lifetime, so it does not count.
///
/// An array or a slice cannot be a whole key or a segment of a path either, since a macro reads its
/// brackets as a list of keys. Inside another type, as in `Vec<[u8; 2]>`, it can.
pub fn is_typeable_key(key: &str) -> bool {
    let erased_lifetime = key
        .match_indices("'_")
        .any(|(at, _)| !key[at + 2..].starts_with('\''));
    let reads_as_list = key.starts_with('[') || key.contains(".[");
    !key.contains('&') && !erased_lifetime && !reads_as_list
}
