//! Small text-splitting utilities shared by the wiring-message parsers and rewrites.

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

/// Split a generic argument list on its top-level commas, so a nested `<…>`, `(…)`, or
/// `[…]` argument (e.g. a generic context or a `Params` tuple) is kept whole, and the `->` of a
/// function-pointer type does not count as a closing bracket. A bracket or a comma that is a
/// character, as the `'<'` in the name of a `Symbol!`, is part of its argument.
pub fn split_top_level(args: &str) -> Vec<&str> {
    let mut depth: i32 = 0;
    let mut parts = Vec::new();
    let mut start = 0;
    let mut previous = None;
    let mut literal_end = 0;
    for (i, c) in args.char_indices() {
        if i < literal_end {
            continue;
        }
        match c {
            '\'' => literal_end = i + char_literal_len(&args[i..]).unwrap_or(0),
            '<' | '(' | '[' => depth += 1,
            // The `>` of a function pointer's `->` closes no bracket.
            '>' if previous == Some('-') => {}
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&args[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        previous = Some(c);
    }
    parts.push(&args[start..]);
    parts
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
