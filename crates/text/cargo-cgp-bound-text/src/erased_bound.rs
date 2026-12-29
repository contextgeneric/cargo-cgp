//! Recognizing the text of a bound whose lifetimes the tool has erased.

use cargo_cgp_syntax::{last_segment, split_generics};

use crate::lifetime_instance::split_lifetimes;

/// Whether `bound`, as in `&'static u8: serde::Shown`, states the same as `erased`, as in
/// `&u8: Shown`. The first is a bound in the compiler's message, and the second is one that the
/// tool printed after it erased the lifetimes.
///
/// Postcondition: the two are the same text once every lifetime is left out, with the binder of a
/// `for<'a>` and the `+ 'static` that the compiler adds to a trait object. The trait of `bound` may
/// also have a path where `erased` has its bare name.
///
/// Precondition: `erased` has the bare name of its trait only where no other trait has that name.
/// So a trait with a path of its own choice in its message, as `serde`'s, is the one that `erased`
/// means.
pub fn is_bound_of_erased(bound: &str, erased: &str) -> bool {
    let (bound, erased) = (without_lifetimes(bound), without_lifetimes(erased));
    bound == erased || with_bare_trait(&bound) == erased
}

/// Whether the compiler added a lifetime to a trait object in `bound`, as in
/// `Box<(dyn Shown + 'static)>`.
pub fn has_object_lifetime(bound: &str) -> bool {
    let (parts, _) = split_lifetimes(bound);
    parts.concat().contains(OBJECT_LIFETIME)
}

/// What is left of the lifetime of a trait object, which the compiler writes last, without the
/// lifetime itself.
const OBJECT_LIFETIME: &str = " + )";

/// `text` without its lifetimes. The commas between two lifetimes stay, so their number still
/// tells two types apart.
fn without_lifetimes(text: &str) -> String {
    let (parts, _) = split_lifetimes(text);
    let bare = without_binders(&parts.concat()).replace(OBJECT_LIFETIME, ")");
    without_object_parentheses(&bare)
}

/// `text` without each `for<>` or `for<, >`, which is a binder whose lifetimes are gone.
fn without_binders(text: &str) -> String {
    let mut kept = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("for<") {
        let (before, binder) = rest.split_at(at);
        kept.push_str(before);
        let names = binder["for<".len()..].trim_start_matches([',', ' ']);
        match names.strip_prefix("> ") {
            Some(after) => rest = after,
            None => {
                kept.push_str("for<");
                rest = &binder["for<".len()..];
            }
        }
    }
    kept + rest
}

/// `text` without the parentheses around each trait object. The compiler writes them where the
/// object has a lifetime or a second bound, so they come and go with the lifetime.
fn without_object_parentheses(text: &str) -> String {
    let mut kept = String::new();
    // Whether each open parenthesis is one of an object.
    let mut open = Vec::new();
    for (at, c) in text.char_indices() {
        let is_of_object = match c {
            '(' => {
                open.push(text[at..].starts_with("(dyn "));
                open.last().copied()
            }
            ')' => open.pop(),
            _ => None,
        };
        if is_of_object != Some(true) {
            kept.push(c);
        }
    }
    kept
}

/// `bound` with the bare name of its trait in place of a path.
fn with_bare_trait(bound: &str) -> String {
    let Some((ty, trait_ref)) = bound.split_once(": ") else {
        return bound.to_owned();
    };
    let path = split_generics(trait_ref).map_or(trait_ref, |(path, _)| path);
    let qualifier = path.len() - last_segment(path).len();
    format!("{ty}: {}", &trait_ref[qualifier..])
}
