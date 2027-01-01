//! Causes in a source error, such as one that an error raiser takes.

use cgp::prelude::*;

use crate::ErrorKindFix;

/// A cause in a source error. Each variant has the name of its struct, as in the enum that holds
/// every domain's causes, so this one widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum ErrorLeaf {
    /// A source error without an error kind.
    SourceWithoutErrorKind(SourceWithoutErrorKind),
}

/// A type without the `ErrorImplKind` that a provider or a function asks for, as an error raiser
/// does to dispatch on the kind. The type does not implement `core::error::Error`, and its crate
/// declares no kind for it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct SourceWithoutErrorKind {
    /// The type, e.g. `ConfigError`.
    pub source: String,
    /// The context that raises it, or the one that the failure is about where nothing raises it,
    /// e.g. `App`. It keeps each context's cause apart.
    pub context: String,
    /// The impl and the route a `help` names. They are not part of the leaf's identity.
    pub fix: ErrorKindFix,
}
