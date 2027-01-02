//! The name of a dispatch walk, which records the trait and the method that it dispatches.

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
