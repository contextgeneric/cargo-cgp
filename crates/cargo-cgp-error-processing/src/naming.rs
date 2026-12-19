//! The naming rule CGP macros follow for the names they invent.

/// Whether `name` is a name CGP's macros reserve for an item they generate: two underscores at each
/// end of a non-empty name that neither starts nor ends with an underscore of its own
/// (`__Context__`, `__a__`), the convention every CGP macro follows, so a name with a lone or an
/// inner pair of underscores (`__init`, `snake__case`) is the program's own.
pub fn is_reserved_name(name: &str) -> bool {
    name.strip_prefix("__")
        .and_then(|tail| tail.strip_suffix("__"))
        .is_some_and(|inner| !inner.is_empty() && !inner.starts_with('_') && !inner.ends_with('_'))
}

/// The reserved identifiers in `text`: names wrapped in double underscores, the convention every
/// CGP macro follows for the names it invents (`__Context__`, and the lifetime `'__a__` the
/// dispatch walks generate), each returned without a lifetime's quote. A suggestion that inserts
/// one names something the program cannot write, since only the expansion declares it.
pub fn reserved_names(text: &str) -> Vec<&str> {
    reserved_ranges(text)
        .into_iter()
        .map(|(start, end)| &text[start..end])
        .collect()
}

/// The byte ranges of the reserved identifiers in `text`, in order, as [`reserved_names`] reads
/// them.
fn reserved_ranges(text: &str) -> Vec<(usize, usize)> {
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut ranges = Vec::new();
    let mut offset = 0;
    while let Some(found) = text[offset..].find("__") {
        let start = offset + found;
        let preceded = text[..start].chars().next_back().is_some_and(is_ident);
        let end = text[start..]
            .find(|c: char| !is_ident(c))
            .map_or(text.len(), |len| start + len);
        if !preceded && is_reserved_name(&text[start..end]) {
            ranges.push((start, end));
        }
        offset = end.max(start + 2);
    }
    ranges
}

/// The help on a suggestion whose generated lifetime the tool wrote as the elided `'_`.
pub const ELIDED_LIFETIME_HELP: &str = "write the lifetime as `'_`";

/// `text` with each generated reserved lifetime written as the elided lifetime `'_`, for a
/// suggestion that would insert a lifetime only an expansion declares, such as the `'__a__` of a
/// dispatch walk in `Cow<'__a__, str>`.
///
/// Postcondition: `Some(t)` exactly when `text` holds a reserved name that `is_generated` accepts
/// and every such name is a lifetime, written `'name`; `t` is `text` with each of those lifetimes
/// replaced by `'_` and every other character kept.
pub fn elide_generated_lifetimes(
    text: &str,
    is_generated: impl Fn(&str) -> bool,
) -> Option<String> {
    let generated: Vec<(usize, usize)> = reserved_ranges(text)
        .into_iter()
        .filter(|&(start, end)| is_generated(&text[start..end]))
        .collect();
    if generated.is_empty() {
        return None;
    }
    let mut elided = String::with_capacity(text.len());
    let mut kept = 0;
    for (start, end) in generated {
        let quote = start
            .checked_sub(1)
            .filter(|&quote| text[quote..].starts_with('\''))?;
        elided.push_str(&text[kept..quote]);
        elided.push_str("'_");
        kept = end;
    }
    elided.push_str(&text[kept..]);
    Some(elided)
}

/// The trait and the method a dispatch walk's name records, or `None` when `name` is not a walk's.
///
/// `#[derive_dispatch]` and `#[cgp_auto_dispatch]` name each method's walk
/// `{prefix}{Trait}__{method}`, with `prefix` the walks' shared prefix, `__CgpDispatchWalk__`.
///
/// Postcondition: `Some((t, m))` exactly when `name` is `prefix`, then `t`, then `__`, then `m`,
/// with `t` and `m` non-empty and `t` holding no `__` of its own.
pub fn dispatch_walk_name<'a>(name: &'a str, prefix: &str) -> Option<(&'a str, &'a str)> {
    let (trait_name, method) = name.strip_prefix(prefix)?.split_once("__")?;
    (!trait_name.is_empty() && !method.is_empty()).then_some((trait_name, method))
}
