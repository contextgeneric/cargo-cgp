//! The facts a leaf carries for its `help`s alone, which are not part of its identity.

/// A method a `help` tells the reader to call: `to_optional` on a core builder before an optional
/// one's `set`, or `downcast_fields` on an extractor in place of `downcast`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SuggestedCall {
    /// The method to call, e.g. `downcast_fields`.
    pub method: String,
    /// The method the call replaces, e.g. `downcast`, or `None` for a call made first.
    pub replaces: Option<String>,
    /// The path that imports the method's trait, e.g. `cgp::core::field::impls::CanDowncastFields`,
    /// since the data traits are not in the prelude. `None` when no public path is found.
    pub trait_path: Option<String>,
}

/// The builder steps a `help` names for a field a builder lacks or holds twice: a
/// [`Leaf::FieldsNotSet`](crate::diagnosis::Leaf::FieldsNotSet) or a
/// [`Leaf::FieldAlreadySet`](crate::diagnosis::Leaf::FieldAlreadySet). It is
/// carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct StepsFix {
    /// The steps that set each field the leaf names, in the leaf's order.
    pub fields: Vec<FieldSteps>,
    /// The operation the fields must be set before, such as `finalize_build`, or `None` when a
    /// builder step's own call needs them.
    pub before: Option<String>,
}

/// The builder steps that set one field.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldSteps {
    /// The field, e.g. `config`.
    pub field: String,
    /// Each step's method that sets the field, in definition order, e.g. `["build_config"]`.
    pub steps: Vec<String>,
}

impl StepsFix {
    /// Leave out the step whose method is `step` from every field's list.
    pub fn without_step(&mut self, step: &str) {
        for field in &mut self.fields {
            field.steps.retain(|listed| listed != step);
        }
    }
}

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
