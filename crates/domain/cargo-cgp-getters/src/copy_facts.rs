//! What the decision on a getter's owned return asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

/// A method whose body calls `copy_value`, over the context's types.
#[cgp_module(HasCopiedReturnType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod copied_return_types {
    use super::{HasDefIdType, HasTyType};

    /// A method of a trait whose body in an impl calls `copy_value`. A getter's body does so for
    /// its return.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct CopiedReturn {
        /// The method, as the trait of the program declares it. For a `#[cgp_getter]`, that is the
        /// consumer trait, although the call stands in impls of the provider trait.
        pub method: DefId,
        /// The type that the trait declares for its return, or `None` when that type holds a
        /// lifetime that each call of the method chooses. A lifetime of the method that its own
        /// `where` clause names is a parameter instead, and the type is given with it.
        pub return_ty: Option<Ty>,
    }
}

/// Listing the methods that copy what they return.
#[cgp_component(CopiedReturnLister)]
#[use_type(HasSpanType.Span, HasCopiedReturnType.CopiedReturn)]
pub trait CanListCopiedReturns {
    /// The methods of traits whose body has a call of CGP's `copy_value` that the macro call behind
    /// `caret` wrote, in the order of the crate's bodies. For each getter that returns an owned
    /// value, `#[cgp_auto_getter]` writes one such call, and `#[cgp_getter]` one in the impl of
    /// each provider that it gives the getter.
    ///
    /// The outermost macro call is meant, so when a macro of the program writes several getter
    /// traits, the methods of all of them are listed. There is none when no macro wrote `caret`.
    ///
    /// The body is the one that an impl of the trait gives, so a call in the trait's own default
    /// does not count. A method with several such calls or impls is listed for each. A call in a
    /// closure or in a function inside the method does not count, and neither does one in a
    /// function of no trait.
    fn copied_returns_at(&self, caret: Span) -> Vec<CopiedReturn>;
}

/// A parameter of a method, over the context's types.
#[cgp_module(HasMethodParamType)]
#[use_type(HasTyType.Ty)]
pub mod method_param_types {
    use super::HasTyType;

    /// A parameter of a method, as its trait declares it.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct MethodParam {
        /// Its name, or `_` for a pattern that is not a name. The receiver's is `self`, which no
        /// other parameter can have.
        pub name: String,
        /// Its type, for a message alone: an associated type of the trait's `Self` stands in it as
        /// a parameter that is named `Self::Request`, since that is how the trait can write it.
        pub ty: Ty,
        /// Whether that type is a `&mut` reference.
        pub is_mut_ref: bool,
    }
}

/// Listing the parameters of a method.
#[cgp_component(MethodParamLister)]
#[use_type(HasDefIdType.DefId, HasMethodParamType.MethodParam)]
pub trait CanListMethodParams {
    /// The parameters of `method`, a method that a trait declares, in their order, with the
    /// receiver first. A lifetime that a call chooses is left out of their types.
    fn method_params(&self, method: DefId) -> Vec<MethodParam>;
}

/// Checking whether a type is `Copy`.
#[cgp_component(CopyChecker)]
#[use_type(HasTyType.Ty)]
pub trait CanCheckCopy {
    /// Whether `ty` implements `Copy`, without any bound to rely on. Lifetimes are left out of the
    /// answer, as [`CanCheckHolds`](cargo_cgp_facts::CanCheckHolds) leaves them out.
    fn is_copy(&self, ty: Ty) -> bool;
}
