//! The facts a leaf carries for its `help`s alone, which are not part of its identity.

/// What a `help` names for a
/// [`Leaf::PayloadWithoutTrait`](crate::diagnosis::Leaf::PayloadWithoutTrait). It is carried for
/// the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct PayloadFix {
    /// Whether the payload is a type of the checked crate, through `#[fundamental]` wrappers such
    /// as `Box`, so an impl of the trait for it does not conflict with the macro's blanket impl.
    pub local: bool,
}

/// What a `help` names for a
/// [`Leaf::SourceWithoutErrorKind`](crate::diagnosis::Leaf::SourceWithoutErrorKind): whether the
/// program owns the source type, the formatting trait it implements, and how the context's wiring
/// routes its raiser. It is carried for the `help` and is not part of the leaf's
/// identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ErrorKindFix {
    /// Whether the source type is a type of the checked crate, which may implement
    /// `core::error::Error` for it.
    pub local: bool,
    /// The formatting trait a raiser would format the source through: `Display` when the solver
    /// confirms it, else `Debug`, or `None` when the type implements neither.
    pub format: Option<FormatTrait>,
    /// How the context's own wiring routes `ErrorRaiserComponent`, when it routes it in a form the
    /// route help can rewrite.
    pub route: Option<ErrorRoute>,
}

/// A formatting trait a source error's raiser can format it through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatTrait {
    /// `core::fmt::Display`.
    Display,
    /// `core::fmt::Debug`.
    Debug,
}

impl FormatTrait {
    /// The trait's name as a `help` writes it.
    pub fn name(self) -> &'static str {
        match self {
            FormatTrait::Display => "Display",
            FormatTrait::Debug => "Debug",
        }
    }
}

/// How a context's own `DelegateComponent` entry routes its error raiser's component.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ErrorRoute {
    /// The component's bare key, wired to the raiser that lacks the source's kind, as
    /// `ErrorRaiserComponent: RaiseAnyhowError`.
    BareKey {
        /// The component's key, e.g. `ErrorRaiserComponent`.
        component: String,
        /// The raiser the key names, e.g. `RaiseAnyhowError`.
        provider: String,
    },
    /// A redirect of the component's key, from an `open` statement or a `=> @path` entry, whose
    /// per-type entries under the path route each source.
    Redirect {
        /// The path the key redirects to, e.g. `@ErrorRaiserComponent` for `open` or `@app.errors`.
        path: String,
    },
}
