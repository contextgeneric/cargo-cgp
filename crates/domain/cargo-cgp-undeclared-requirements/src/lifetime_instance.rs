//! Recognizing the text of a bound as an instance of one over every lifetime.

/// Whether `bound` holds wherever `declared` does, by its lifetimes alone, as
/// `__Context__: CanBorrow<'static>` and `for<'c> __Context__: CanBorrow<'c>` do for
/// `for<'b> __Context__: CanBorrow<'b>`. Both are the compiler's text, and either may lack its
/// type.
///
/// Postcondition: the two are the same text after their binders, once each lifetime of the binder
/// of `declared` stands for one lifetime in all of its places. Each other lifetime has to be the
/// same. Two places of `'_` can be two lifetimes, so they do not count as one.
pub fn is_instance_over_lifetimes(bound: &str, declared: &str) -> bool {
    let (names, declared) = split_binder(declared);
    let (_, bound) = split_binder(bound);
    let ((declared_text, declared_lifetimes), (text, lifetimes)) =
        (split_lifetimes(declared), split_lifetimes(bound));
    if declared_text != text || declared_lifetimes.len() != lifetimes.len() {
        return false;
    }
    let mut given: Vec<(&str, &str)> = Vec::new();
    declared_lifetimes
        .into_iter()
        .zip(lifetimes)
        .all(|(name, lifetime)| {
            if !names.contains(&name) {
                return name == lifetime;
            }
            let earlier = given.iter().find(|(known, _)| *known == name);
            if let Some((_, earlier)) = earlier {
                return *earlier == lifetime && lifetime != ANONYMOUS;
            }
            given.push((name, lifetime));
            true
        })
}

/// The lifetime that the program leaves without a name.
const ANONYMOUS: &str = "'_";

/// The lifetimes of the `for<'a, 'b>` that `bound` starts with, if any, and the rest of `bound`.
pub(crate) fn split_binder(bound: &str) -> (Vec<&str>, &str) {
    let binder = bound
        .strip_prefix("for<")
        .and_then(|rest| rest.split_once("> "));
    binder.map_or((Vec::new(), bound), |(names, rest)| {
        (names.split(", ").collect(), rest)
    })
}

/// `text` in the parts around its lifetimes, and the lifetimes, such as `'b`, in their order. The
/// quotes of a character, as `'b'` in the name of a field, make no lifetime.
fn split_lifetimes(text: &str) -> (Vec<&str>, Vec<&str>) {
    let (mut parts, mut lifetimes) = (Vec::new(), Vec::new());
    let mut start = 0;
    let mut searched = 0;
    while let Some(at) = text[searched..].find('\'').map(|found| searched + found) {
        let after = &text[at + 1..];
        let name_len = after
            .find(|next: char| next != '_' && !next.is_alphanumeric())
            .unwrap_or(after.len());
        let end = at + 1 + name_len;
        if name_len == 0 || text[end..].starts_with('\'') {
            let closing = after
                .find('\'')
                .map_or(text.len(), |quote| at + 1 + quote + 1);
            searched = closing;
            continue;
        }
        parts.push(&text[start..at]);
        lifetimes.push(&text[at..end]);
        start = end;
        searched = end;
    }
    parts.push(&text[start..]);
    (parts, lifetimes)
}
