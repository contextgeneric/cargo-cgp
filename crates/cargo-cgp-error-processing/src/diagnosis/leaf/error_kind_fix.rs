//! What the helps of a source error without an error kind name, decided over facts the driver
//! reads, so the decision is tested without a compiler.

use super::{ErrorKindFix, ErrorRoute, FormatTrait};

/// What the driver reads about the context's own `DelegateComponent` entry for its error raiser's
/// component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaiserEntryFacts {
    /// The entry's key, e.g. `ErrorRaiserComponent`.
    pub component: String,
    /// The entry's `Delegate`, e.g. `RaiseAnyhowError`.
    pub provider: String,
    /// The path the `Delegate` redirects to, when it is a `RedirectLookup`, e.g. `@app.errors`.
    pub redirect_path: Option<String>,
    /// Whether the `Delegate` is the raiser whose bound failed.
    pub names_raiser: bool,
}

/// What the driver reads about a source error without an error kind and its context's wiring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorKindFacts {
    /// Whether the source type is a type of the checked crate.
    pub local: bool,
    /// Whether the solver confirms that the source implements `Display`.
    pub display: bool,
    /// Whether the solver confirms that the source implements `Debug`.
    pub debug: bool,
    /// The context's own entry of the raiser's component, or `None` without an entry of that
    /// concrete key, as under a namespace's blanket join.
    pub entry: Option<RaiserEntryFacts>,
}

/// The fix facts of a source error without an error kind.
///
/// Postcondition: `local` is the facts' own; `format` is `Display` when the source implements it,
/// else `Debug` when it implements that, else `None`; `route` is `Redirect` with the entry's path
/// when the entry redirects, else `BareKey` with the entry's key and `Delegate` when the entry
/// names the failing raiser, else `None`.
pub fn error_kind_fix(facts: ErrorKindFacts) -> ErrorKindFix {
    let format = if facts.display {
        Some(FormatTrait::Display)
    } else if facts.debug {
        Some(FormatTrait::Debug)
    } else {
        None
    };
    let route = facts.entry.and_then(|entry| match entry.redirect_path {
        Some(path) => Some(ErrorRoute::Redirect { path }),
        None if entry.names_raiser => Some(ErrorRoute::BareKey {
            component: entry.component,
            provider: entry.provider,
        }),
        None => None,
    });
    ErrorKindFix {
        local: facts.local,
        format,
        route,
    }
}
