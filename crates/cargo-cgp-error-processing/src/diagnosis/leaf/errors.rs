//! Causes in a source error that an error raiser takes.

use cgp::prelude::*;

use crate::diagnosis::leaf::ErrorKindFix;

/// A cause in a source error. Each variant has the name it has in
/// [`Leaf`](crate::diagnosis::Leaf), so the enum widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum ErrorLeaf {
    /// A source error without an error kind.
    SourceWithoutErrorKind(SourceWithoutErrorKind),
}

/// A source error that an error raiser dispatches on its `ErrorImplKind`, which the type lacks:
/// it implements no `core::error::Error`, and its crate declares no kind for it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SourceWithoutErrorKind {
    /// The source error's type, e.g. `ConfigError`.
    pub source: String,
    /// The context that raises it, e.g. `App`, which keeps each context's cause apart.
    pub context: String,
    /// The impl and the route a `help` names. Like [`NearMiss`](super::NearMiss), it is not
    /// part of the leaf's identity.
    pub fix: ErrorKindFix,
}
