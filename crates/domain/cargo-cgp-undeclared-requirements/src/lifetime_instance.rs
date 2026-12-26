//! Recognizing the text of a bound as an instance of one over every lifetime.

/// Whether `bound` holds wherever `declared` does, by its lifetimes alone, as
/// `__Context__: CanBorrow<'static>` and `for<'c> __Context__: CanBorrow<'c>` do for
/// `for<'b> __Context__: CanBorrow<'b>`. Both are the compiler's text, and either may lack its
/// type.
///
/// Postcondition: the two are the same text after their binders, once each lifetime of the binder
/// of `declared` stands for one lifetime in all of its places. Each other lifetime has to be the
/// same, and none of the binder of `bound`: one `'c` of the program does not stand for every `'c`.
/// A reference without a lifetime has the lifetime `'_`. Two places of `'_` can be two
/// lifetimes, so they do not count as one. A lifetime that a type in `bound` binds itself, as in
/// `for<'a> fn(&'a u8)`, is known there alone, so none of the binder stands for it.
///
/// The compiler can write another lifetime in `declared` by a name of its binder. The two then read
/// as one.
pub fn is_instance_over_lifetimes(bound: &str, declared: &str) -> bool {
    let (names, declared) = split_binder(declared);
    let (every, bound) = split_binder(bound);
    let ((declared_text, declared_lifetimes), (text, lifetimes)) =
        (split_lifetimes(declared), split_lifetimes(bound));
    if declared_text != text || declared_lifetimes.len() != lifetimes.len() {
        return false;
    }
    let bound_inside = lifetimes_bound_inside(bound);
    let mut given: Vec<(&str, &str)> = Vec::new();
    declared_lifetimes
        .into_iter()
        .zip(lifetimes)
        .all(|(name, lifetime)| {
            if !names.contains(&name) {
                return name == lifetime && !every.contains(&lifetime);
            }
            if bound_inside.contains(&lifetime) {
                return false;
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

/// The lifetimes of each `for<'a, 'b>` in `text`.
fn lifetimes_bound_inside(text: &str) -> Vec<&str> {
    let binders = text.split("for<").skip(1);
    binders
        .filter_map(|rest| rest.split_once('>'))
        .flat_map(|(names, _)| names.split(", "))
        .collect()
}

/// `text` in the parts around its lifetimes, and the lifetimes, such as `'b`, in their order. A
/// reference without one gives [`ANONYMOUS`]. The quotes of a character, as `'b'` in the name of a
/// field, make no lifetime.
fn split_lifetimes(text: &str) -> (Vec<&str>, Vec<&str>) {
    let (mut parts, mut lifetimes) = (Vec::new(), Vec::new());
    let mut start = 0;
    let mut searched = 0;
    while let Some(at) = text[searched..]
        .find(['\'', '&'])
        .map(|found| searched + found)
    {
        let is_reference = text[at..].starts_with('&');
        let place = if is_reference { at + 1 } else { at };
        let written = lifetime_at_start(&text[place..]);
        if written.is_none() && !is_reference {
            let after = &text[at + 1..];
            searched = after
                .find('\'')
                .map_or(text.len(), |closing| at + 1 + closing + 1);
            continue;
        }
        parts.push(&text[start..place]);
        lifetimes.push(written.unwrap_or(ANONYMOUS));
        start = place + written.map_or(0, str::len);
        // The space after the lifetime of a reference goes with it.
        if is_reference && written.is_some() && text[start..].starts_with(' ') {
            start += 1;
        }
        searched = start;
    }
    parts.push(&text[start..]);
    (parts, lifetimes)
}

/// The lifetime that `text` starts with, or `None` for a character in quotes and any other text.
fn lifetime_at_start(text: &str) -> Option<&str> {
    let name = text.strip_prefix('\'')?;
    let len = name
        .find(|next: char| next != '_' && !next.is_alphanumeric())
        .unwrap_or(name.len());
    (len > 0 && !name[len..].starts_with('\'')).then(|| &text[..len + 1])
}
