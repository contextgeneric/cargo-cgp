//! What the decisions on a misused trait ask of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

/// What stands in the brackets after a trait's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentKind {
    /// The type `__Context__`, which CGP's macros write for the context.
    Context,
    /// Another type.
    Type,
    /// A lifetime.
    Lifetime,
    /// A constant, or a `_`.
    Other,
    /// What the trait's associated item is, as in `Item = u8`.
    AssociatedItem,
}

impl ArgumentKind {
    /// Whether the argument is a type, the context included.
    pub fn is_type(self) -> bool {
        matches!(self, ArgumentKind::Context | ArgumentKind::Type)
    }
}

/// What a bound is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedType {
    /// `Self` or `__Context__`, by name. Each is the context in the impl of a macro of CGP that has
    /// the parameter `__Context__`, apart from the `Self` of a provider's impl, which is the
    /// provider.
    Context,
    /// Another type parameter by itself.
    Param,
    /// Any other type.
    Other,
}

/// How the source writes an impl, over the context's types.
#[cgp_module(HasWrittenImplTypes)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub mod written_impl_types {
    use super::{ArgumentKind, BoundedType, HasDefIdType, HasSpanType};

    /// The type that an impl is for.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SelfType {
        /// A struct, an enum, or a union, by its path.
        Provider(DefId),
        /// A path that names no definition: a primitive, or a name that does not resolve.
        NoDefinition,
        /// Any other type, such as a tuple, a type alias, or a type parameter.
        Other,
    }

    /// An argument in the brackets after a trait's name.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct WrittenArgument {
        /// What the argument is.
        pub kind: ArgumentKind,
        /// Where it stands.
        pub span: Span,
    }

    /// A trait that an impl names.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct WrittenTrait {
        /// The trait.
        pub trait_did: DefId,
        /// Where the last segment of its path stands, without the arguments.
        pub name: Span,
        /// The arguments of that segment, in the written order, with the associated items last.
        pub arguments: Vec<WrittenArgument>,
    }

    /// A trait bound of an impl.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct WrittenBound {
        /// What the bound is on.
        pub bounded: BoundedType,
        /// The trait that bounds it.
        pub bound: WrittenTrait,
    }

    /// An impl with a type parameter `__Context__`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ContextImpl {
        /// The impl.
        pub impl_did: DefId,
        /// The whole impl.
        pub span: Span,
        /// The parameter `__Context__`, which stands at the call of the macro.
        pub context_param: Span,
        /// The type that the impl is for.
        pub self_type: SelfType,
        /// The trait that the impl implements, or `None` when its name does not resolve.
        pub header: Option<WrittenTrait>,
        /// Whether the name of that trait stands on the program's own text, and not on what a macro
        /// of CGP or of the program wrote. The trait of a `#[cgp_fn]` stands on the function's
        /// name, so it counts.
        pub is_header_written: bool,
        /// The trait bounds of the expanded impl: those beside its parameters, and then those of
        /// its `where` clause. A bound whose trait does not resolve is left out.
        pub bounds: Vec<WrittenBound>,
    }

    /// An impl whose type stands at a place that a decision asks about.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ImplForType {
        /// The type that the impl is for.
        pub self_type: SelfType,
        /// The trait that the impl implements, or `None` when its name does not resolve.
        pub trait_did: Option<DefId>,
        /// Whether a macro wrote the path of that trait, one of CGP or one of the program.
        pub is_header_from_macro: bool,
        /// The names of the impl's own parameters: its lifetimes, its types, and its constants.
        pub params: Vec<String>,
    }
}

/// Listing the impls that CGP's macros give a context parameter.
#[cgp_component(ContextImplLister)]
#[prefix(@cargo_cgp.trait_misuse in DefaultNamespace)]
#[use_type(HasWrittenImplTypes.ContextImpl)]
pub trait CanListContextImpls {
    /// The trait impls of this crate that have a type parameter named `__Context__`, in the order
    /// of the crate's items. A `#[cgp_impl]` whose header names no context, a `#[cgp_fn]`, a
    /// `#[cgp_module]`, and a component's own blanket impls have one.
    ///
    /// The answer reads the source of the impls and what their paths resolve to. It works out no
    /// impl, so a decision can ask while the compiler does.
    fn context_impls(&self) -> Vec<ContextImpl>;
}

/// Listing the impls for the type at a place.
#[cgp_component(TypeImplLister)]
#[prefix(@cargo_cgp.trait_misuse in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasWrittenImplTypes.ImplForType)]
pub trait CanListTypeImpls {
    /// The trait impls of this crate whose `Self` type stands on exactly the bytes of `span`, in
    /// the order of the crate's items. The impls that one macro writes can share a place.
    fn impls_for_type_at(&self, span: Span) -> Vec<ImplForType>;
}

/// Counting the type parameters of a trait.
#[cgp_component(TypeParamCounter)]
#[prefix(@cargo_cgp.trait_misuse in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanCountTypeParams {
    /// How many type parameters the trait `trait_did` declares. `Self`, lifetimes, and constants do
    /// not count.
    fn type_param_count(&self, trait_did: DefId) -> usize;
}

/// Recognizing a provider without the marker that CGP's macros write beside its impl.
#[cgp_component(MissingMarkerRecognizer)]
#[prefix(@cargo_cgp.trait_misuse in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanRecognizeMissingMarker {
    /// Whether no impl of `IsProviderFor` is for the type `provider` and the component `key`. One
    /// for some contexts alone, or for some arguments of the type or the key, is such an impl too.
    /// One for a type parameter is not.
    ///
    /// `false` when `key` is no struct, enum, or union, and in a program without `IsProviderFor`.
    fn lacks_marker(&self, provider: DefId, key: Ty) -> bool;
}
