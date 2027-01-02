//! Splitting the text of a path or a type at its segments and its arguments.

use crate::string_literal::string_literal_end;

/// The last `::`-separated segment of a path, so `cgp::prelude::IsProviderFor` becomes
/// `IsProviderFor` and a component key matches the compiler's unqualified item name.
pub fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path).trim()
}

/// Split `Path<args>` into its path (`Path`) and the raw argument text (`args`), requiring
/// the string to be a single generic application closed by a trailing `>`.
pub fn split_generics(s: &str) -> Option<(&str, &str)> {
    let lt = s.find('<')?;
    let args = s.strip_suffix('>')?.get(lt + 1..)?;
    Some((&s[..lt], args))
}

/// Split a generic argument list on its top-level commas, so a nested `<…>`, `(…)`, `[…]`, or `{…}`
/// argument (e.g. a generic context or a `Params` tuple) is kept whole, and the `->` of a
/// function-pointer type does not count as a closing bracket. A bracket or a comma that is a
/// character, as the `'<'` in the name of a `Symbol!`, is part of its argument, and so is one in a
/// string.
pub fn split_top_level(args: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (comma, _) in top_level_chars(args).filter(|(_, c)| *c == ',') {
        parts.push(&args[start..comma]);
        start = comma + 1;
    }
    parts.push(&args[start..]);
    parts
}

/// Split `text` at the first `separator` that is in no bracket, string, or character, as
/// [`split_top_level`] does at each comma. The closing bracket of `text` itself can start the
/// separator, as the `>::` in `HasItem<u8>>::Item`.
///
/// Precondition: `separator` is not empty.
pub fn split_once_top_level<'a>(text: &'a str, separator: &str) -> Option<(&'a str, &'a str)> {
    let (at, _) = top_level_chars(text).find(|&(at, _)| text[at..].starts_with(separator))?;
    Some((&text[..at], &text[at + separator.len()..]))
}

/// The characters of `text` that are in no bracket, string, or character literal, with their byte
/// offsets. The outermost brackets and quotes themselves count, and nothing counts after a bracket
/// that closes `text` from within.
fn top_level_chars(text: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut depth = 0_i32;
    let mut previous = None;
    let mut literal_end = 0;
    text.char_indices().filter(move |&(at, c)| {
        if at < literal_end {
            return false;
        }
        let is_top_level = depth == 0;
        match c {
            '\'' => literal_end = at + char_literal_len(&text[at..]).unwrap_or(0),
            '"' => literal_end = string_literal_end(text, at),
            '<' | '(' | '[' | '{' => depth += 1,
            // The `>` of a function pointer's `->` closes no bracket.
            '>' if previous == Some('-') => {}
            '>' | ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        previous = Some(c);
        is_top_level
    })
}

/// The length of the character that `text` starts with, as `'a'` or `'\''`, with its quotes. `None`
/// for a lifetime, which has no quote after its name.
///
/// Precondition: `text` starts with a quote.
fn char_literal_len(text: &str) -> Option<usize> {
    let mut chars = text.char_indices().skip(1);
    let (_, first) = chars.next()?;
    let closing = if first == '\\' {
        // What the backslash escapes can be a quote itself.
        chars.next();
        chars.find(|(_, c)| *c == '\'')
    } else {
        chars.next().filter(|(_, c)| *c == '\'')
    };
    closing.map(|(at, quote)| at + quote.len_utf8())
}
