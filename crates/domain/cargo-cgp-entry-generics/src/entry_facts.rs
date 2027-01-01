//! What the decisions on an entry's generic parameters ask of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

/// A generic parameter that an impl declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImplParam {
    /// The number that tells the parameter from the others of its impl.
    pub index: u32,
    /// The parameter's name, such as `T` or `'a`.
    pub name: String,
    /// The place of its declaration.
    pub range: ByteRange,
    /// What the parameter stands for.
    pub kind: ParamKind,
}

/// What a generic parameter stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// A type.
    Type,
    /// A constant.
    Const,
    /// A lifetime.
    Lifetime,
}

/// A bound on an associated type, such as `T: Table<Delegate = Provider>`, by the parameters that
/// it names, each by its [`index`](ImplParam::index).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamBinding {
    /// The parameters of the bounded type and of the trait's arguments.
    pub inputs: Vec<u32>,
    /// The parameters of the type that the associated type equals.
    pub outputs: Vec<u32>,
}

/// Which of the traits that a wiring entry implements on its table a trait is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryTrait {
    /// `DelegateComponent`, whose impl maps the key to the entry's value.
    Table,
    /// `IsProviderFor`, whose impl stands beside it.
    Marker,
}

/// An impl that declares a parameter, over the context's types.
#[cgp_module(HasParamImplType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod param_impl_types {
    use super::{HasDefIdType, HasTyType, ImplParam};

    /// A trait impl of this crate, with the one of its parameters that was asked for.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ParamImpl {
        /// The impl.
        pub impl_did: DefId,
        /// The trait that it implements.
        pub trait_did: DefId,
        /// The type that it implements the trait for: the key of a namespace's entry, and the
        /// table of a context's.
        pub self_ty: Ty,
        /// The first type among the trait's arguments, which is the key of a context's entry.
        pub first_arg: Option<Ty>,
        /// The parameters that the trait's arguments and `self_ty` name. One that several of them
        /// name stands there for each.
        pub header_params: Vec<u32>,
        /// The parameter that was asked for.
        pub param: ImplParam,
    }
}

/// A trait bound on a parameter, over the context's types.
#[cgp_module(HasParamBoundType)]
#[use_type(HasDefIdType.DefId)]
pub mod param_bound_types {
    use super::HasDefIdType;

    /// A bound such as `T: Table<…>` on a type parameter itself.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ParamBound {
        /// The index of the parameter.
        pub param: u32,
        /// The name of the parameter.
        pub name: String,
        /// The trait that bounds it.
        pub trait_did: DefId,
    }
}

/// Finding the impls that declare a parameter.
#[cgp_component(ParamImplLister)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasParamImplType.ParamImpl)]
pub trait CanListParamImpls {
    /// Every trait impl of this crate that declares a parameter of its own on exactly the bytes of
    /// `span`, with the first such parameter. A macro that copies the parameters of an entry or of
    /// a provider's impl puts each copy on the place of the original, so one place can give several
    /// impls. Those of a loop's entries, which share its variables, are among them.
    ///
    /// So are the impls of every call of one macro of the program. Those of the call that `span`
    /// comes from stand first, and the others follow, each in the order of the crate's items.
    fn impls_with_param_at(&self, span: Span) -> Vec<ParamImpl>;
}

/// Listing the trait bounds on the parameters of an impl.
#[cgp_component(ParamBoundLister)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasParamBoundType.ParamBound)]
pub trait CanListParamBounds {
    /// The trait bounds of the impl `impl_did` that are on a type parameter itself, those that the
    /// compiler adds, such as `Sized`, included. They stand in the compiler's order, which is not
    /// always the written one.
    fn param_bounds(&self, impl_did: DefId) -> Vec<ParamBound>;
}

/// Listing the parameters of an impl with the bounds that can settle them.
#[cgp_component(ImplParamLister)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListImplParams {
    /// The parameters that the impl `impl_did` declares, in the order that it declares them.
    fn impl_params(&self, impl_did: DefId) -> Vec<ImplParam>;

    /// The bounds of the impl `impl_did` on associated types, apart from one on the impl's own
    /// trait reference. Such a bound asks for what the impl itself gives, and the compiler lets it
    /// bind no parameter.
    fn param_bindings(&self, impl_did: DefId) -> Vec<ParamBinding>;
}

/// Listing the parameters that a type names.
#[cgp_component(NamedParamLister)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanListNamedParams {
    /// The indices of the parameters that `ty` names, at any depth, each once, in the order in
    /// which `ty` first names them. A lifetime that a `for<'x>` inside `ty` binds is no parameter.
    fn params_named_in(&self, ty: Ty) -> Vec<u32>;
}

/// Writing a type in the place of a parameter.
#[cgp_component(ParamReplacer)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReplaceParam {
    /// The type `ty` of the impl `impl_did` with `value` in the place of the parameter whose index
    /// is `param`. The other parameters stay.
    ///
    /// Precondition: `param` is the index of a type parameter that the impl declares.
    fn replace_param(&self, ty: Ty, impl_did: DefId, param: u32, value: Ty) -> Ty;
}

/// Recognizing the traits that a wiring entry implements on its table.
#[cgp_component(EntryTraitReader)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadEntryTrait {
    /// Which of CGP's two traits of a wiring entry `trait_did` is, or `None` for any other trait. A
    /// trait of the program with the name of either is another one.
    fn entry_trait(&self, trait_did: DefId) -> Option<EntryTrait>;
}

/// Reading what a `type` statement binds.
#[cgp_component(StatementTypeReader)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadStatementType {
    /// The type that the `type` statement behind the impl `impl_did` binds, such as the `Vec<T>` of
    /// `type Scalar = Vec<T>;`, or `None` when another form of entry wrote the impl. The impl maps
    /// its key to that type inside `UseType`, which the program did not write.
    fn statement_type(&self, impl_did: DefId) -> Option<Ty>;
}

/// Describing the namespace that an entry is in, with each type in it by its own name.
#[cgp_component(OwnNameNamespaceDescriber)]
#[prefix(@cargo_cgp.entry_generics in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanDescribeNamespaceByOwnName {
    /// The namespace that the impl `impl_did` has an entry in, as a program names it: by its trait
    /// alone, such as `AppNamespace`, or with the arguments that come before the table, such as
    /// `DefaultImpls1<ShowImplComponent>`. A type among the arguments prints without its path and
    /// with its lifetimes erased, also before any diagnostic printed one.
    fn describe_namespace_by_own_name(&self, impl_did: DefId) -> String;
}
