//! What the decisions on a check table ask of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

use crate::CheckForm;

/// The impl that an entry of a check table stands for, over the context's types.
#[cgp_module(HasCheckImplType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod check_impl_types {
    use super::{CheckForm, HasDefIdType, HasTyType};

    /// An impl of a check trait, which has `CanUseComponent` as a supertrait. The compiler accepts
    /// the impl only when the context can use the component.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct CheckImpl {
        /// The impl.
        pub impl_did: DefId,
        /// The context that the entry checks.
        pub context: Ty,
        /// The key of the component that the entry checks.
        pub component: Ty,
        /// The parameters that the entry checks the component at, a tuple for several. `None` at
        /// the unit parameters `()`, as for an entry that names none.
        pub params: Option<Ty>,
        /// The macro that wrote the check trait, or `None` when no check macro did.
        pub form: Option<CheckForm>,
    }
}

/// Finding the check that a place in the source stands for.
#[cgp_component(CheckImplFinder)]
#[use_type(HasSpanType.Span, HasCheckImplType.CheckImpl)]
pub trait CanFindCheckImpls {
    /// The first check impl whose context stands at exactly `span`. A check macro puts the context
    /// on the key that the entry names, or on each parameter of an entry that lists more parameters
    /// than keys, so the caret of a failed check is that span. In a check impl that the program
    /// writes, the context stands where it is written.
    ///
    /// Several checks can stand at one place, as the two of `ShowerComponent` in the entry
    /// `[ShowerComponent, ReaderComponent]: [u8, String]` do. Each check of an entry that names no
    /// parameters stands alone at its key.
    ///
    /// A table with `#[check_providers]` checks its providers and not a context, so its impls are
    /// left out.
    fn check_impl_at(&self, span: Span) -> Option<CheckImpl>;
}

/// Telling whether a component takes parameters.
#[cgp_component(ParameterizedComponentRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeParameterizedComponent {
    /// Whether the consumer trait of the component whose key is `key` has a parameter: a type, a
    /// lifetime, or a constant. A type that is no component's key has none.
    fn takes_params(&self, key: Ty) -> bool;
}

/// Listing the parameters at which a check would pass.
#[cgp_component(PassingParamsLister)]
#[use_type(HasTyType.Ty, HasCheckImplType.CheckImpl)]
pub trait CanListPassingParams {
    /// The parameters that the context of `check` can use its component at, each as the one type
    /// that an entry writes, a tuple for several. The answer can rely on the bounds that the impl
    /// of `check` declares. Lifetimes are left out of it, so a check can still fail on one.
    ///
    /// Each comes from the impl of a provider, whether the context wires that provider or not, and
    /// also where a macro wrote the impl, in the compiler's order. So two impls can give the same
    /// ones. An impl gives none when the component and the context leave a part of its parameters
    /// open, also when that part is a lifetime. One for every `I` still gives the `I` of a key such
    /// as `FooKeyComponent<I>`. An impl for the unit parameters gives none.
    fn passing_params(&self, check: &CheckImpl) -> Vec<Ty>;
}

/// Telling which check macro wrote a part of the program.
///
/// A stage asks this of its own context too, since name resolution reports the repeated name of a
/// check trait before the compiler can answer anything else.
#[cgp_component(CheckMacroReader)]
#[use_type(HasSpanType.Span)]
pub trait CanReadCheckMacro {
    /// The check macro whose expansion `span` comes from, or `None` when no check macro wrote it. A
    /// name that the program writes in a check table is the program's. The macro is known by the
    /// last segment of the path that calls it, so a program's own macro of the same name counts.
    ///
    /// Postcondition: the answer comes from `span` alone and asks the compiler nothing, so a stage
    /// can ask at any time.
    fn check_macro_at(&self, span: Span) -> Option<CheckForm>;
}

/// Reading the check that an impl stands for.
#[cgp_component(CheckImplReader)]
#[use_type(HasDefIdType.DefId, HasCheckImplType.CheckImpl)]
pub trait CanReadCheckImpl {
    /// The check that the trait impl `impl_did` stands for, or `None` when `CanUseComponent` is not
    /// among the supertraits that the declaration of its trait lists. A table with
    /// `#[check_providers]` gives such a trait, so its impls stand for no check of a context.
    ///
    /// A trait of the program's own can list `CanUseComponent` more than once. The check is then of
    /// the component that comes first.
    fn check_impl_of(&self, impl_did: DefId) -> Option<CheckImpl>;
}

/// Telling a check of a table from one that the program writes.
#[cgp_component(TableCheckRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeTableCheck {
    /// Whether `check_components!` or `delegate_and_check_components!` wrote the impl `impl_did`,
    /// also where a macro of the program calls it. The macro is known by its definition, so an
    /// import under another name changes nothing, and a program's own macro of the same name does
    /// not count.
    fn is_table_check(&self, impl_did: DefId) -> bool;
}

/// Printing a type with its lifetimes.
#[cgp_component(LifetimeTyPrinter)]
#[use_type(HasTyType.Ty)]
pub trait CanPrintTyWithLifetimes {
    /// The type `ty` as the compiler's own messages print it, by its shortest path and with each
    /// lifetime by its name, such as `&'static str` or `Borrowed<'a>`. A list of types keeps the
    /// compiler's form.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn print_ty_with_lifetimes(&self, ty: Ty) -> String;
}
