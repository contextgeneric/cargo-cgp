//! What the decisions on an undeclared trait or inner provider ask of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

/// The type of a call's identity: `HirId` on the compiler's context.
#[cgp_type]
pub trait HasCallType {
    /// The identity of a call expression in the program.
    type Call: Copy;
}

/// A generic parameter of a trait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitParam {
    /// Its name.
    pub name: String,
    /// Whether it is a type, and not a lifetime or a constant.
    pub is_type: bool,
}

/// What a decision reads of a call and of the impl around it, over the context's types.
#[cgp_module(HasBodyCallTypes)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasCallType.Call)]
pub mod body_call_types {
    use super::{HasCallType, HasDefIdType, HasTyType};

    /// A type as the program writes it.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WrittenType {
        /// A type parameter by itself. In a provider's impl, `Self` is one too, since the macro
        /// writes the context's parameter for it.
        Param(DefId),
        /// The `Self` of an impl, which is given.
        ImplSelf(DefId),
        /// Another path that names a definition, such as a struct or a type alias.
        Definition,
        /// Any other type, such as a primitive or a reference.
        Other,
    }

    /// The type that a method's receiver is declared with.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ReceiverType {
        /// The annotation of its `let`, without references.
        Annotated(WrittenType),
        /// The type of a function's parameter, without references.
        Parameter(Ty),
        /// Nothing declares one, as for the result of another call.
        Unread,
    }

    /// A call in the body of a function.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct BodyCall {
        /// The call itself.
        pub call: Call,
        /// The name of the function that it calls.
        pub function: String,
        /// The type before the function's name, as in `Self::greet(…)`, or `None` for the call of a
        /// method, `self.greet()`.
        pub qualifier: Option<WrittenType>,
        /// The nearest trait impl around the call, or `None` when it is in none.
        pub impl_did: Option<DefId>,
    }

    /// What an impl implements, and for which types.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ImplHeader {
        /// The trait.
        pub trait_did: DefId,
        /// The type that the impl is for.
        pub self_type: Ty,
        /// The first type among the trait's arguments, as the context is in the impl of a provider,
        /// or `None` when the trait takes no type.
        pub first_argument: Option<Ty>,
    }

    /// A function that a trait declares.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TraitFunction {
        /// The trait.
        pub trait_did: DefId,
        /// The function.
        pub function: DefId,
        /// Whether the function is a method, with a `self`.
        pub has_receiver: bool,
    }
}

/// Listing the calls at a place.
#[cgp_component(BodyCallLister)]
#[use_type(HasSpanType.Span, HasBodyCallTypes.BodyCall)]
pub trait CanListBodyCalls {
    /// The calls in this crate whose function's name overlaps `caret`, in the order of the crate's
    /// bodies, where a closure has a body of its own. Within a body, an outer call stands before
    /// those in its arguments. The calls that one macro writes can share a place.
    ///
    /// A method call counts, and so does a call through a type, `Type::function(…)`. A call of a
    /// function by its path, or of a function in a variable, does not, and neither does a function
    /// that is passed on without a call.
    fn body_calls_at(&self, caret: Span) -> Vec<BodyCall>;
}

/// Reading the type that a receiver is declared with.
#[cgp_component(ReceiverTypeReader)]
#[use_type(HasBodyCallTypes.ReceiverType, HasCallType.Call)]
pub trait CanReadReceiverType {
    /// What the receiver of the method call `call` is declared with, when it is a variable. A
    /// variable that only copies another, as `let again = self;` declares, is read as the other
    /// one, and an annotation on the way decides.
    ///
    /// `Unread` for a receiver that is no variable, for the parameter of a closure, and for a
    /// variable that a pattern binds or whose `let` has no annotation and another value.
    ///
    /// Precondition: `call` is the call of a method.
    fn receiver_type(&self, call: Call) -> ReceiverType;
}

/// Reading what an impl implements.
#[cgp_component(ImplHeaderReader)]
#[use_type(HasDefIdType.DefId, HasBodyCallTypes.ImplHeader)]
pub trait CanReadImplHeader {
    /// The trait of the impl `impl_did`, with the types that the impl is over.
    ///
    /// Precondition: `impl_did` is the impl of a trait.
    fn impl_header(&self, impl_did: DefId) -> ImplHeader;
}

/// Listing what an impl bounds by a trait.
#[cgp_component(BoundedTypeLister)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanListBoundedTypes {
    /// The types that the bounds of the impl `impl_did` are on, of those by the trait `trait_did`,
    /// whatever arguments the trait has there. An impl that declares no such bound gives none.
    fn types_bounded_by(&self, impl_did: DefId, trait_did: DefId) -> Vec<Ty>;
}

/// Naming a type parameter.
#[cgp_component(TypeParamNamer)]
#[use_type(HasTyType.Ty)]
pub trait CanNameTypeParam {
    /// The name of the type parameter that `ty` is, or `None` when it is another type.
    fn type_param_name(&self, ty: Ty) -> Option<String>;
}

/// Finding the type that a parameter of an impl is.
#[cgp_component(ImplParamFinder)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanFindImplParam {
    /// The type parameter `param` as a type of the impl `impl_did`, or `None` when it is the
    /// parameter of something else, such as a function inside the impl.
    fn impl_param(&self, impl_did: DefId, param: DefId) -> Option<Ty>;
}

/// Recognizing a blanket trait.
#[cgp_component(BlanketTraitRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeBlanketTrait {
    /// Whether the trait `trait_did` has an impl for a type parameter whose bounds lead to CGP, as
    /// the trait of a `#[cgp_fn]` with a dependency has.
    ///
    /// A bound leads to CGP when its trait is one of CGP's own crates, a consumer trait, or a trait
    /// of this kind again, within four steps. A trait of CGP's own crates does not count, and both
    /// traits of a component do.
    fn is_blanket_trait(&self, trait_did: DefId) -> bool;
}

/// Listing the functions of a name.
#[cgp_component(TraitFunctionLister)]
#[use_type(HasBodyCallTypes.TraitFunction)]
pub trait CanListTraitFunctions {
    /// The functions named `name` that a trait declares, in this crate or another, whatever the
    /// trait is. The traits of this crate stand first, in the order of the source.
    fn trait_functions(&self, name: &str) -> Vec<TraitFunction>;
}

/// Finding where a definition stands.
#[cgp_component(DefinitionLocator)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub trait CanLocateDefinition {
    /// The place that the compiler's messages give the definition `item`: for a trait, its header,
    /// without its items.
    fn definition_span(&self, item: DefId) -> Span;
}

/// Listing the parameters of a trait.
#[cgp_component(TraitParamLister)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListTraitParams {
    /// The generic parameters of the trait `trait_did` without `Self`: the lifetimes, and then the
    /// types and the constants, each in the order of the declaration.
    fn trait_params(&self, trait_did: DefId) -> Vec<TraitParam>;
}

/// Reading the arguments that a call gives a trait.
#[cgp_component(FixedArgumentReader)]
#[use_type(HasCallType.Call, HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadFixedArguments {
    /// The arguments of its trait that `call` fixes when it calls `function`: one for each
    /// parameter of the trait after `Self` and those that `leading` gives.
    ///
    /// `leading` holds the trait's `Self` and the arguments after it that are known. Each argument
    /// that `call` writes is then compared with the type that `function` declares for it, where its
    /// type can be read without the compiler's type check. With `skip_receiver`, the first argument
    /// is compared with the second declared type.
    ///
    /// `None` for a parameter that the call leaves open, or whose type holds an open part or a
    /// lifetime. A type can hold a generic parameter of the function around the call or of its
    /// impl.
    ///
    /// Precondition: each parameter of the trait is a type, and `leading` holds `Self` at least and
    /// no more types than the trait takes with it.
    fn fixed_arguments(
        &self,
        call: Call,
        function: DefId,
        leading: &[Ty],
        skip_receiver: bool,
    ) -> Vec<Option<Ty>>;
}

/// Writing the bound by a trait.
#[cgp_component(TraitBoundPrinter)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanPrintTraitBound {
    /// The trait `trait_did` with `arguments`, one for each of its parameters after `Self`, as a
    /// bound writes it: `CanFormatPair<(u32, u64)>`. A parameter without an argument stands by its
    /// name.
    ///
    /// Each name is without its path. A definition of another crate has the name on the shortest
    /// public path to it, which a re-export can change, whatever name the program imports it by.
    /// Arguments at the end are left out where they equal the defaults of their parameters.
    ///
    /// Precondition: each parameter of the trait is a type.
    fn print_trait_bound(&self, trait_did: DefId, arguments: &[Option<Ty>]) -> String;
}
