//! Parsing rustc's "the trait bound `…` is not satisfied" header, and its notes on required impls.

use cargo_cgp_syntax::{last_segment, split_generics};

use crate::required_bound;

/// The bound that an `E0277` ``the trait bound `App: HasName` is not satisfied`` message is about,
/// or `None` for any other message.
pub fn unmet_bound_in_text(text: &str) -> Option<&str> {
    bound_and_tail(text).map(|(bound, _)| bound)
}

/// The bound of the header in `text`, and what follows `is not satisfied`.
fn bound_and_tail(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("the trait bound `")?
        .split_once("` is not satisfied")
}

/// The parsed pieces of a "the trait bound `S: Trait<…>` is not satisfied" message: the form
/// rustc opens a trait-bound failure with. The plan of a resolved failure uses the parse on its own
/// to *classify* a main message (is this a `CanUseComponent` failure? does the header already name
/// the leaf bound?) before it words the diagnostic around it.
pub struct ParsedTraitBound<'a> {
    /// The bound's self type, e.g. `Rectangle` or `f64`.
    pub subject: &'a str,
    /// The whole bound as printed, e.g. `f64: std::cmp::Eq`.
    pub bound: &'a str,
    /// The trait path's last segment, e.g. `CanUseComponent` or `Eq`.
    pub trait_name: &'a str,
    /// The raw generic-argument text of the trait, e.g. `AreaCalculatorComponent, Rectangle`,
    /// empty when the trait has no generics.
    pub args: &'a str,
    /// Whatever follows `is not satisfied`, usually empty.
    pub tail: &'a str,
}

/// Parse a "the trait bound `…` is not satisfied" message, or return `None` for any other
/// message shape.
pub fn parse_trait_bound(message: &str) -> Option<ParsedTraitBound<'_>> {
    let (bound, tail) = bound_and_tail(message)?;
    // `Self: Trait<…>`: the first `: ` separates the self type from the trait, and neither a
    // path (`::`) nor a generic argument inside the self type contains a colon *followed by a
    // space*, so this split cannot land inside either.
    let (subject, trait_ref) = bound.split_once(": ")?;

    let (path, args) = match split_generics(trait_ref) {
        Some((path, args)) => (path, args),
        None => (trait_ref, ""),
    };
    Some(ParsedTraitBound {
        subject,
        bound,
        trait_name: last_segment(path),
        args,
        tail,
    })
}

/// The type and the trait of a ``required for `App` to implement `HasName` `` note, which names a
/// bound that fails since another one does, or `None` for any other message.
pub fn required_impl_in_text(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("required for `")?
        .strip_suffix('`')?
        .split_once("` to implement `")
}

/// The bounds that `text`, a message, a label, or a note of rustc's, says a type has to meet, each
/// as its type and its trait, without a `for<'a>` in front of either:
///
/// - **a note,** ``required for `App` to implement `CanGreet` ``
/// - **a help,** ``the trait `CanGreet` is not implemented for `App` ``. rustc adds a second line
///   only where the one impl of the trait is for another type, and the macros of `cgp` write an
///   impl for every type
/// - **a bound in quotes** anywhere, as in ``doesn't satisfy `App: CanGreet` or `App: CanWave` ``
pub fn quoted_bounds(text: &str) -> Vec<(&str, &str)> {
    let quoted: Vec<&str> = text.split('`').skip(1).step_by(2).collect();
    let bounds = match quoted[..] {
        [ty, trait_ref] if required_impl_in_text(text).is_some() => vec![(ty, trait_ref)],
        [trait_ref, ty] if text.contains("` is not implemented for `") => vec![(ty, trait_ref)],
        _ => quoted.into_iter().filter_map(required_bound).collect(),
    };
    let outside = |(ty, trait_ref)| (without_binder(ty), without_binder(trait_ref));
    bounds.into_iter().map(outside).collect()
}

/// `text` without the `for<'a>` that it can start with.
fn without_binder(text: &str) -> &str {
    let binder = text.strip_prefix("for<");
    binder
        .and_then(|rest| rest.split_once("> "))
        .map_or(text, |(_, rest)| rest)
}
