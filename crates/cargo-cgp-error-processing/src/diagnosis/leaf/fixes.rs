//! The facts a leaf carries for its `help`s alone, which are not part of its identity.

use crate::diagnosis::leaf::{KeySegment, RoutingHint};
use crate::diagnosis::node::PartialValue;

/// What a missing field's `help`s can name. It rides on a
/// [`Leaf::Field`](crate::diagnosis::Leaf::Field) but is not part of the leaf's identity: every
/// equality and hash treats two values alike, so one missing field reached through requirements
/// that state its type differently stays one cause, and
/// [`Leaf::reconcile_fix`](crate::diagnosis::Leaf::reconcile_fix) keeps only what every route
/// agrees on.
#[derive(Debug, Clone, Default)]
pub struct FieldFix {
    /// Whether adding the field is confirmed to fix the cause: its struct implements `HasField` for
    /// another field, so it derives it. A struct with no `HasField` impl may lack the derive too.
    pub confirmed: bool,
    /// The type the requirement gives the field (the `f64` of
    /// `HasField<Symbol!("height"), Value = f64>`), or `None` when no requirement states a concrete
    /// one.
    pub ty: Option<String>,
    /// A field the struct carries whose name is a likely slip of the missing one
    /// ([`similar_name`](crate::diagnosis::similar_name)), such as `first_name` for `frist_name`.
    pub similar: Option<String>,
    /// The `Index<N>` tag of the tuple field the missing field's name is the position of, when the
    /// struct is a tuple struct and the tag was written as `Symbol!("N")`.
    pub index_tag: Option<String>,
}

/// A variant the enum declares whose name is a likely slip of a missing one
/// ([`similar_name`](crate::diagnosis::similar_name)). Like [`FieldFix`], it is carried for a
/// `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct NearMiss(pub Option<String>);

/// What a `help` names for a [`Leaf::MissingWiring`](crate::diagnosis::Leaf::MissingWiring). Like
/// [`NearMiss`], it is carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct MissingWiringFix {
    /// A key the context wires that is a likely slip of the missing one
    /// ([`similar_key`](crate::diagnosis::similar_key)).
    pub similar: Option<String>,
    /// The statement the context's wiring lacks when no lookup reaches the entries it wires for the
    /// component ([`routing_hint`](crate::diagnosis::routing_hint)).
    pub routing: Option<RoutingHint>,
}

/// What a `help` names for a
/// [`Leaf::MissingRedirectWiring`](crate::diagnosis::Leaf::MissingRedirectWiring). Like
/// [`NearMiss`], it is carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct MissingRedirectWiringFix {
    /// A key the context wires that is a likely slip of the missing path
    /// ([`similar_key`](crate::diagnosis::similar_key)), such as `@App.GreeterComponent` for
    /// `@app.GreeterComponent`.
    pub similar: Option<String>,
    /// The generic key the near miss should be written as, when it lacks a segment for one of its
    /// component's parameters ([`key_segment_fix`](crate::diagnosis::key_segment_fix)), for a
    /// `help` in place of the near miss's.
    pub segment: Option<KeySegment>,
    /// The fieldless variant whose `Nil` payload a dispatch step looks up at the path.
    pub nil_payload: NilPayloadFix,
}

/// What a `help` names for a [`Leaf::NotAProvider`](crate::diagnosis::Leaf::NotAProvider). Like
/// [`NearMiss`], it is carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct NotAProviderFix {
    /// The adapter types that make the wired type a provider of the slot's trait, each confirmed by
    /// the solver (`WithProvider<ReadName>` for a hand-written getter).
    pub adapters: Vec<Adapter>,
    /// The other components the wired type is a provider of, each confirmed by the solver for the
    /// same context: the likely mix-up of a provider wired under the wrong key.
    pub provides: Vec<ProvidedComponent>,
    /// What serves the slot where the wired type is a CGP core provider that cannot.
    pub core: Option<CoreProviderHint>,
}

/// An adapter type applied to a wired type, with the `use` path its name needs when the prelude
/// does not export it (`Promote` comes from `cgp::extra::handler`, `WithProvider` from the
/// prelude).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    /// The adapter applied to the wired type, e.g. `Promote<Double>`.
    pub ty: String,
    /// The path a `use` imports the adapter by, or `None` when the prelude exports it or no public
    /// path is found.
    pub import: Option<String>,
}

/// A component a wired type provides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvidedComponent {
    /// The component's provider trait, e.g. `Farewell`.
    pub provider_trait: String,
    /// The component's marker, the key to wire it under, e.g. `FarewellComponent`.
    pub component: String,
}

/// What serves a slot a CGP core provider cannot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreProviderHint {
    /// `UseField` is wired for a multi-method getter, which has no `UseField` impl; `UseFields`
    /// serves it.
    UseFields,
    /// `UseDelegate` is wired for a component that does not declare `#[derive_delegate]`; an `open`
    /// statement dispatches on the component's parameters without it. `component` is the key to
    /// open, and `params` the names of the parameters the entries' paths end in.
    OpenDispatch {
        /// The component marker to open.
        component: String,
        /// The names of the component's parameters, one path segment each.
        params: Vec<String>,
    },
    /// `UseDispatch` is wired for a component that does not declare `#[derive_dispatch]`, which
    /// implements the provider trait for `UseDispatch`.
    DeriveDispatch {
        /// The component's consumer trait, which takes the attribute, e.g. `CanEncode`.
        consumer: String,
    },
    /// `UseDyn<Tag>` is wired for a component that does not declare `#[derive_dyn]`, which
    /// implements the provider trait for `UseDyn`.
    DeriveDyn {
        /// The component's consumer trait, which takes the attribute, e.g. `CanGreet`.
        consumer: String,
    },
}

/// The derive a `help` names for a
/// [`Leaf::DataTraitUnimplemented`](crate::diagnosis::Leaf::DataTraitUnimplemented), when one can
/// be added to the type. Like [`NearMiss`], it is carried for the `help` and is not part of the
/// leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct DeriveFix(pub Option<String>);

/// The provider a `help` names for a
/// [`Leaf::WiringWithoutProviderFor`](crate::diagnosis::Leaf::WiringWithoutProviderFor), to write
/// the entry that replaces a hand-written `DelegateComponent` impl. Like [`NearMiss`], it is
/// carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct EntryFix(pub Option<String>);

/// A method a `help` tells the reader to call: `to_optional` on a core builder before an optional
/// one's `set`, or `downcast_fields` on an extractor in place of `downcast`. Like [`NearMiss`], it
/// is carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct MethodFix(pub Option<SuggestedCall>);

/// The method a [`MethodFix`] names.
#[derive(Debug, Clone, PartialEq, Eq)]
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
/// [`Leaf::FieldAlreadySet`](crate::diagnosis::Leaf::FieldAlreadySet). Like [`NearMiss`], it is
/// carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct StepsFix {
    /// The steps that set each field the leaf names, in the leaf's order.
    pub fields: Vec<FieldSteps>,
    /// The operation the fields must be set before, such as `finalize_build`, or `None` when a
    /// builder step's own call needs them.
    pub before: Option<String>,
}

/// The builder steps that set one field.
#[derive(Debug, Clone, PartialEq, Eq)]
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
/// [`Leaf::CopiedFieldNotCopy`](crate::diagnosis::Leaf::CopiedFieldNotCopy): the borrowed form of
/// the field's type, and whether `CloneField` serves it. Like [`NearMiss`], it is carried for the
/// `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct CopiedFieldFix {
    /// The borrowed form of the field's type.
    pub borrow: BorrowShape,
    /// Whether the solver confirms that the field's type is `Clone`, so `CloneField` reads it.
    pub clone: bool,
}

/// The borrowed form an implicit argument takes for a field's type, which the `#[implicit]`
/// conversions accept: a `String` as `&str`, an `Option<String>` as `Option<&str>`, and any other
/// `T` as `&T`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BorrowShape {
    /// A `String`, borrowed as `&str`.
    Str,
    /// An `Option<String>`, borrowed as `Option<&str>`.
    OptionStr,
    /// Any other type `T`, borrowed as `&T`.
    #[default]
    Ref,
}

/// The type an implicit argument writes to borrow a field of type `field_ty` in the form `shape`.
///
/// Postcondition: `"&str"` for `Str`, `"Option<&str>"` for `OptionStr`, and `&` followed by
/// `field_ty` for `Ref`.
pub fn borrowed_type(shape: BorrowShape, field_ty: &str) -> String {
    match shape {
        BorrowShape::Str => "&str".to_owned(),
        BorrowShape::OptionStr => "Option<&str>".to_owned(),
        BorrowShape::Ref => format!("&{field_ty}"),
    }
}

/// What a `help` names for a
/// [`Leaf::PayloadWithoutTrait`](crate::diagnosis::Leaf::PayloadWithoutTrait). Like [`NearMiss`],
/// it is carried for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct PayloadFix {
    /// Whether the payload is a type of the checked crate, through `#[fundamental]` wrappers such
    /// as `Box`, so an impl of the trait for it does not conflict with the macro's blanket impl.
    pub local: bool,
}

/// What a `help` names for a
/// [`Leaf::SourceWithoutErrorKind`](crate::diagnosis::Leaf::SourceWithoutErrorKind): whether the
/// program owns the source type, the formatting trait it implements, and how the context's wiring
/// routes its raiser. Like [`NearMiss`], it is carried for the `help` and is not part of the leaf's
/// identity.
#[derive(Debug, Clone, Default)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// What a `help` names for a [`Leaf::Bound`](crate::diagnosis::Leaf::Bound) that `UseDyn<Tag>`'s
/// impl puts on the value its field holds. Like [`NearMiss`], it is carried for the `help` and is
/// not part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct BoundFix(pub Option<BoundHint>);

/// What a `UseDyn<Tag>` component needs where its field's value lacks the generated dyn trait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundHint {
    /// The field that `Tag` names holds a value that dereferences to a trait object other than the
    /// generated dyn trait's, such as the consumer trait's object.
    DynField {
        /// The field `Tag` names, e.g. `greeter`.
        field: String,
        /// The generated dyn trait with its context, e.g. `DynGreeter<App>`.
        dyn_trait: String,
        /// The component's consumer trait, e.g. `CanGreet`.
        consumer: String,
    },
    /// The context is a partial value of extensible data. A field's trait object is over the
    /// struct, never over its builder, so dyn providers are not supported on a partial context.
    DynOnPartial {
        /// The partial value the component is called on.
        context: PartialValue,
    },
}

/// What a `help` names for a [`Leaf::AssocTypeMismatch`](crate::diagnosis::Leaf::AssocTypeMismatch)
/// below a dispatch walk's step: the implementation that gives a variant's associated type, which
/// must give the first variant's type. Like [`NearMiss`], it is carried for the `help` and is not
/// part of the leaf's identity.
#[derive(Debug, Clone, Default)]
pub struct DispatchMismatchFix(pub Option<DispatchMismatchOwner>);

/// What gives the associated type of a dispatched variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchMismatchOwner {
    /// The provider the context wires for the variant's payload, under `#[derive_dispatch]`.
    Provider,
    /// The payload's own impl of the trait, under `#[cgp_auto_dispatch]`.
    PayloadImpl,
}

/// The fieldless variant whose payload a dispatch step looks up at a missing redirect path that
/// ends in `Nil`, for the `help` of a [`MissingRedirectWiringFix`].
#[derive(Debug, Clone, Default)]
pub struct NilPayloadFix {
    /// Whether the path's last segment is `Nil`, read when the leaf is classified.
    pub nil_key: bool,
    /// The fieldless variant whose dispatch step the path is below, e.g. `Empty`.
    pub variant: Option<String>,
}

/// Equality and hashing that treat every value alike, for the facts a leaf carries for its `help`s
/// alone.
macro_rules! identity_free {
    ($ty:ty) => {
        impl PartialEq for $ty {
            fn eq(&self, _: &Self) -> bool {
                true
            }
        }

        impl Eq for $ty {}

        impl std::hash::Hash for $ty {
            fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
        }
    };
}

identity_free!(FieldFix);
identity_free!(NearMiss);
identity_free!(MissingWiringFix);
identity_free!(MissingRedirectWiringFix);
identity_free!(NotAProviderFix);
identity_free!(DeriveFix);
identity_free!(EntryFix);
identity_free!(MethodFix);
identity_free!(StepsFix);
identity_free!(CopiedFieldFix);
identity_free!(PayloadFix);
identity_free!(ErrorKindFix);
identity_free!(BoundFix);
identity_free!(DispatchMismatchFix);
identity_free!(NilPayloadFix);
