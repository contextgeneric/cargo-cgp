//! What the decisions on an undeclared trait or inner provider ask of the compiler.

use cargo_cgp_facts::{HasBodyCallTypes, HasCallType, HasDefIdType, HasTyType};
use cgp::prelude::*;

/// How the receiver of a method call is declared, over the context's types.
#[cgp_module(HasReceiverType)]
#[use_type(HasTyType.Ty, HasBodyCallTypes.WrittenType)]
pub mod receiver_types {
    use super::{HasBodyCallTypes, HasTyType};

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
}

/// A function of a trait, over the context's types.
#[cgp_module(HasTraitFunctionType)]
#[use_type(HasDefIdType.DefId)]
pub mod trait_function_types {
    use super::HasDefIdType;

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

/// Reading the type that a receiver is declared with.
#[cgp_component(ReceiverTypeReader)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasReceiverType.ReceiverType, HasCallType.Call)]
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

/// Finding the type that a parameter of an impl is.
#[cgp_component(ImplParamFinder)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanFindImplParam {
    /// The type parameter `param` as a type of the impl `impl_did`, or `None` when it is the
    /// parameter of something else, such as a function inside the impl.
    fn impl_param(&self, impl_did: DefId, param: DefId) -> Option<Ty>;
}

/// Telling whether a type holds another one.
#[cgp_component(HeldTypeRecognizer)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeHeldType {
    /// Whether `held` stands in `ty` at any depth, as `Inner` does in `Scaled<Vec<Inner>>`. A type
    /// holds itself.
    fn holds_type(&self, ty: Ty, held: Ty) -> bool;
}

/// Recognizing a blanket trait.
#[cgp_component(BlanketTraitRecognizer)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeBlanketTrait {
    /// Whether the trait `trait_did` has an impl for a type parameter whose bounds lead to CGP, as
    /// the trait of a `#[cgp_fn]` with a dependency has. An impl for an associated type of another
    /// type, such as `<u8 as Add>::Output`, counts as well.
    ///
    /// A bound leads to CGP when its trait is one of CGP's own crates, a consumer trait, or a trait
    /// of this kind again, within four steps. A trait of CGP's own crates does not count, and both
    /// traits of a component do.
    fn is_blanket_trait(&self, trait_did: DefId) -> bool;
}

/// Listing the functions of a name.
#[cgp_component(TraitFunctionLister)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasTraitFunctionType.TraitFunction)]
pub trait CanListTraitFunctions {
    /// The functions named `name` that a trait declares, in this crate or another, whatever the
    /// trait is. The traits of this crate stand first, in the order of the source.
    fn trait_functions(&self, name: &str) -> Vec<TraitFunction>;
}

/// Telling whether a trait is in scope at a call.
#[cgp_component(CallScopeReader)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasCallType.Call, HasDefIdType.DefId)]
pub trait CanReadCallScope {
    /// Whether the trait `trait_did` is in scope at `call`, as the compiler's look-up of a method
    /// takes it: the module declares it or imports it, or the function around the call imports it.
    /// An import under another name counts, and so does one without a name, `as _`.
    ///
    /// Precondition: the trait declares an item with the name of the function that `call` calls.
    fn is_in_scope_at(&self, trait_did: DefId, call: Call) -> bool;
}

/// Reading the arguments that a call gives a trait.
#[cgp_component(FixedArgumentReader)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasCallType.Call, HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadFixedArguments {
    /// The arguments of its trait that `call` fixes when it calls `function`: one for each
    /// parameter of the trait after `Self` and those that `leading` gives.
    ///
    /// `leading` holds the trait's `Self` and the arguments after it that are known. Each argument
    /// that `call` writes is then compared with the type that `function` declares for it, where its
    /// type can be read without the compiler's type check. With `skip_receiver`, the first argument
    /// is compared with the second declared type. A function that is passed on without a call has
    /// no arguments, and fixes nothing.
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

/// Reading the arguments that the header of an impl gives its trait.
#[cgp_component(HeaderArgumentReader)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadHeaderArguments {
    /// The types among the arguments that the impl `impl_did` gives its trait, in their order,
    /// without the first one. In the impl of a provider that one is the context, and the others are
    /// the arguments of the consumer trait.
    ///
    /// Precondition: `impl_did` is the impl of a trait.
    fn header_arguments(&self, impl_did: DefId) -> Vec<Ty>;
}

/// Writing the bound by a trait.
#[cgp_component(TraitBoundPrinter)]
#[prefix(@cargo_cgp.undeclared_traits in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanPrintTraitBound {
    /// The trait `trait_did` with `arguments`, one for each of its parameters after `Self`, as a
    /// bound writes it: `CanFormatPair<(u32, u64)>`. A parameter without an argument stands by its
    /// name. The trait has the name `name` where one is given.
    ///
    /// Every other name is without its path. A definition of another crate has the name on the
    /// shortest public path to it, which a re-export can change, whatever name the program imports
    /// it by. Arguments at the end are left out where they equal the defaults of their parameters.
    ///
    /// Precondition: each parameter of the trait is a type.
    fn print_trait_bound(
        &self,
        trait_did: DefId,
        name: Option<&str>,
        arguments: &[Option<Ty>],
    ) -> String;
}
