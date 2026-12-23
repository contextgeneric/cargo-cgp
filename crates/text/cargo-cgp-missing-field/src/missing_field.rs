//! Post-processor: turn an unmet `HasField` bound into a missing-field message, where the text
//! shows the field is missing.
//!
//! Meant to run after [`strip_unambiguous_paths`](cargo_cgp_strip_paths::strip_unambiguous_paths)
//! and the resugaring of `Symbol!`, so it matches the bare, resugared `HasField<Symbol!("…")>`
//! form. See
//! `cgp-knowledge-base/cargo-cgp/implementation/post-processing.md` for when it fires and which
//! clauses keep rustc's wording.

use cargo_cgp_item_names::HAS_FIELD_TRAIT;
use cargo_cgp_macro_names::is_reserved_name;
use cargo_cgp_strip_paths::strip_module_paths;

/// The text that opens the unmet-`HasField` clause, once prefixes are stripped and the
/// symbol resugared.
fn clause_opening() -> String {
    format!("the trait `{HAS_FIELD_TRAIT}<Symbol!(\"")
}

/// Does the text show the context implementing `HasField` for at least one field? Both of rustc's
/// "similar impl" phrasings count; their absence across the whole diagnostic means no impls at all.
/// Module paths are stripped first, since rustc prints a trait the module does not import by name
/// qualified (`` implements trait `cgp::macro_prelude::HasField<Tag>` ``). A caller passes a
/// message's fragments joined, since rustc highlights the `is` of `is implemented for it` apart.
pub fn context_has_hasfield_impls(text: &str) -> bool {
    let text = strip_module_paths(text).unwrap_or_else(|| text.to_owned());
    text.contains("is implemented for it")
        || text.contains(&format!("implements trait `{HAS_FIELD_TRAIT}"))
}

/// Rewrite every unmet-`HasField` clause in `text` that names a missing field into
/// `missing field `name` on `Context``, returning the rewritten text when any clause matched (and
/// `None` otherwise). `has_field_impls` says whether the diagnostic shows the context implementing
/// `HasField` for another field, which the caller computes across the whole diagnostic with
/// [`context_has_hasfield_impls`]; without it, or for a numeric tag or a generated context, the
/// clause keeps rustc's wording (see the module documentation).
pub fn rewrite_missing_fields(text: &str, has_field_impls: bool) -> Option<String> {
    if !has_field_impls {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;

    let opening = clause_opening();
    while let Some((before, after_opening)) = rest.split_once(&opening) {
        out.push_str(before);

        let Some((field, context, after_clause)) = parse_clause(after_opening)
            .filter(|(field, context, _)| names_a_missing_field(field, context))
        else {
            out.push_str(&opening);
            rest = after_opening;
            continue;
        };

        changed = true;
        out.push_str(&format!("missing field `{field}` on `{context}`"));
        // Absorb the inline single-impl landmark when it directly follows the clause, so it does
        // not dangle after the rewrite. The separate multi-impl note (when present instead) is
        // left in place.
        rest = consume_inline_landmark(after_clause).unwrap_or(after_clause);
    }

    out.push_str(rest);
    changed.then_some(out)
}

/// Whether a clause's tag and context can name a missing struct field: a tag a field could be
/// named (not starting with a digit) on a context the program wrote (not a `__Name__` parameter a
/// macro generated).
fn names_a_missing_field(field: &str, context: &str) -> bool {
    let numeric = field.starts_with(|c: char| c.is_ascii_digit());
    let generated = is_reserved_name(context);
    !numeric && !generated
}

/// Parse the rest of `the trait `HasField<Symbol!("FIELD")>` is not implemented for `CONTEXT``
/// after its [`clause_opening`], returning the field, the context, and the text after the clause.
fn parse_clause(after_opening: &str) -> Option<(String, String, &str)> {
    let (field, rest) = take_until(after_opening, "\")")?;
    let rest = rest.strip_prefix(">` is not implemented for `")?;
    let (context, rest) = take_until(rest, "`")?;
    Some((field.to_owned(), context.to_owned(), rest))
}

/// If the inline single-impl landmark (`but trait `HasField<…>` is implemented for it`)
/// directly follows, return the text after it; otherwise `None`.
fn consume_inline_landmark(after_clause: &str) -> Option<&str> {
    let trimmed = after_clause.trim_start();
    if !trimmed.starts_with(&format!("but trait `{HAS_FIELD_TRAIT}<")) {
        return None;
    }
    const END: &str = "is implemented for it";
    let index = trimmed.find(END)?;
    Some(&trimmed[index + END.len()..])
}

/// Split `s` at the first occurrence of `delimiter`, returning the text before it and the
/// text after it.
fn take_until<'a>(s: &'a str, delimiter: &str) -> Option<(&'a str, &'a str)> {
    let index = s.find(delimiter)?;
    Some((&s[..index], &s[index + delimiter.len()..]))
}
