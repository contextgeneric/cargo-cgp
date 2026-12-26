//! Post-processor: resugar the `Symbol!` type-level string, on an exact structural match only.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/resugaring.md`.

use cargo_cgp_item_names::{CHARS_TYPE, NIL_TYPE, SYMBOL_TYPE};
use cargo_cgp_syntax::{NameStart, after_opening, find_opening, opening_len};

/// Rewrite every well-formed `Symbol<…>` spine in `text` to its `Symbol!("…")` surface
/// form, returning the rewritten text when any was rewritten (and `None` otherwise). Meant
/// to run after the text's paths are stripped, so it matches the bare `Symbol`, `Chars`, and `Nil`
/// names left once the module paths are gone. The name `Symbol` has to stand alone, so a program's
/// own `MySymbol<…>` is no spine.
pub fn resugar_symbol(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;

    while let Some(index) = find_opening(rest, SYMBOL_TYPE, NameStart::Alone) {
        out.push_str(&rest[..index]);
        let candidate = &rest[index..];
        match parse_symbol(candidate) {
            Some((name, consumed)) => {
                out.push_str(&format!("Symbol!({name:?})"));
                rest = &candidate[consumed..];
                changed = true;
            }
            None => {
                let (opening, after) = candidate.split_at(opening_len(SYMBOL_TYPE));
                out.push_str(opening);
                rest = after;
            }
        }
    }

    out.push_str(rest);
    changed.then_some(out)
}

/// Parse a `Symbol<LEN, spine>` at the start of `input` (which begins with `Symbol<`).
/// Returns the decoded string and the number of bytes consumed, or `None` on any
/// mismatch. `LEN` is the string's byte length (see the `Symbol!` reference), so it is
/// checked against `name.len()`, not the character count.
fn parse_symbol(input: &str) -> Option<(String, usize)> {
    let rest = after_opening(input, SYMBOL_TYPE)?.trim_start();
    let (declared_len, rest) = parse_usize(rest)?;
    let rest = rest.trim_start().strip_prefix(',')?.trim_start();
    let (name, rest) = parse_chars_spine(rest)?;
    let rest = rest.trim_start().strip_prefix('>')?;

    if declared_len != name.len() {
        return None;
    }

    Some((name, input.len() - rest.len()))
}

/// Parse a run of ASCII digits into a `usize`, returning it and the remaining text.
fn parse_usize(input: &str) -> Option<(usize, &str)> {
    let end = input
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(input.len());
    if end == 0 {
        return None;
    }
    Some((input[..end].parse().ok()?, &input[end..]))
}

/// Parse a `Chars<'c', tail>` chain terminated by `Nil`, decoding it to a string and
/// returning the remaining text after the chain.
fn parse_chars_spine(input: &str) -> Option<(String, &str)> {
    if let Some(rest) = input.strip_prefix(NIL_TYPE) {
        return Some((String::new(), rest));
    }

    let rest = after_opening(input, CHARS_TYPE)?.trim_start();
    let (head, rest) = parse_char_literal(rest)?;
    let rest = rest.trim_start().strip_prefix(',')?.trim_start();
    let (tail, rest) = parse_chars_spine(rest)?;
    let rest = rest.trim_start().strip_prefix('>')?;

    let mut name = String::new();
    name.push(head);
    name.push_str(&tail);
    Some((name, rest))
}

/// Parse a single plain character literal `'c'`, returning the character and the remaining
/// text. An escaped or multi-character literal returns `None`, so the enclosing symbol is
/// left unsugared rather than decoded by guesswork.
fn parse_char_literal(input: &str) -> Option<(char, &str)> {
    let rest = input.strip_prefix('\'')?;
    let head = rest.chars().next()?;
    if head == '\'' || head == '\\' {
        return None;
    }
    let rest = rest.strip_prefix(head)?.strip_prefix('\'')?;
    Some((head, rest))
}
