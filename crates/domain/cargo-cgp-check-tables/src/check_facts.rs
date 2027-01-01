//! What the decisions on a check table ask of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

use crate::CheckForm;

/// The impl that an entry of a check table stands for, over the context's types.
#[cgp_module(HasCheckImplType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod check_impl_types {
    use super::{CheckForm, HasDefIdType, HasTyType};

    /// An impl of a check trait, which has `CanUseComponent` as a supertrait, or `IsProviderFor`
    /// for a table with `#[check_providers]`. The compiler accepts the impl only when the context
    /// can use the component, or when the provider provides it for the context.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct CheckImpl {
        /// The impl.
        pub impl_did: DefId,
        /// The check trait that it implements, which is the table's own.
        pub check_trait: DefId,
        /// The context that the entry checks.
        pub context: Ty,
        /// The provider that the entry checks, in a table with `#[check_providers]`.
        pub provider: Option<Ty>,
        /// The key of the component that the entry checks.
        pub component: Ty,
        /// The parameters that the entry checks the component at, a tuple for several. `None` at
        /// the unit parameters `()`, as for an entry that names none.
        pub params: Option<Ty>,
        /// The check macro of CGP's that wrote the impl, also where a macro of the program calls
        /// it. It is known by its definition, so an import under another name changes nothing.
        /// `None` for an impl that the program writes, by hand or by a macro of its own that has
        /// the name of CGP's.
        pub form: Option<CheckForm>,
        /// How many impls of the check trait are for the same types and come from a check macro of
        /// CGP's, this one included when it does. So it is one for an entry that is listed once,
        /// and each repeat gives one more. An impl that the program writes by hand does not count.
        /// For a check of a provider, only the impls for the same mention of the provider count, so
        /// a repeat of the provider in `#[check_providers]` gives none.
        pub times: usize,
    }
}

/// Finding the checks that a place in the source stands for.
#[cgp_component(CheckImplFinder)]
#[prefix(@cargo_cgp.check_tables in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasCheckImplType.CheckImpl)]
pub trait CanFindCheckImpls {
    /// The check impls whose context stands at exactly `span`. A check macro puts the context on
    /// the key that the entry names, or on each parameter of an entry that lists more parameters
    /// than keys, so the caret of a failed check is that span. In a check impl that the program
    /// writes, the context stands where it is written.
    ///
    /// Several checks can stand at one place, as the two of `ShowerComponent` in the entry
    /// `[ShowerComponent, ReaderComponent]: [u8, String]` do. Each check of an entry that names no
    /// parameters stands alone at its key. The checks of the check trait that the source declares
    /// first come first, and those of one trait in the order that they are written.
    ///
    /// A table with `#[check_providers]` checks its providers and not a context, so its impls are
    /// left out.
    fn check_impls_at(&self, span: Span) -> Vec<CheckImpl>;
}

/// Telling whether a component takes parameters.
#[cgp_component(ParameterizedComponentRecognizer)]
#[prefix(@cargo_cgp.check_tables in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeParameterizedComponent {
    /// Whether the consumer trait of the component whose key is `key` has a parameter: a type, a
    /// lifetime, or a constant. A type that is no component's key has none.
    fn takes_params(&self, key: Ty) -> bool;
}

/// Telling whether a component can be used at the unit parameters.
#[cgp_component(UnitParamsRecognizer)]
#[prefix(@cargo_cgp.check_tables in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeUnitParams {
    /// Whether the parameters of the component whose key is `key` can be the unit type `()`.
    ///
    /// They are `()` for a component without parameters, and can be for one with a single type
    /// parameter. Two or more parameters form a tuple, and a lifetime becomes a `Life`, so neither
    /// is ever `()`. A parameter that `key` fixes to another type, as `KeyedComponent<u8>` does, is
    /// not `()` either.
    ///
    /// Bounds on the parameter do not count. A type that is no component's key gives `true`, since
    /// nothing says what its parameters are.
    fn accepts_unit_params(&self, key: Ty) -> bool;
}

/// Telling whether the component of a check is wired.
#[cgp_component(WiredCheckRecognizer)]
#[prefix(@cargo_cgp.check_tables in DefaultNamespace)]
#[use_type(HasCheckImplType.CheckImpl)]
pub trait CanRecognizeWiredCheck {
    /// Whether the context of `check` has an entry for its component, under the bounds that the
    /// impl of `check` declares. An `open` statement and a path that a joined namespace gives the
    /// component are such an entry, also where nothing is wired at the path.
    fn is_wired(&self, check: &CheckImpl) -> bool;
}

/// Listing the parameters at which a check would pass.
#[cgp_component(PassingParamsLister)]
#[prefix(@cargo_cgp.check_tables in DefaultNamespace)]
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
#[prefix(@cargo_cgp.check_tables in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasCheckImplType.CheckImpl)]
pub trait CanReadCheckImpl {
    /// The check that the trait impl `impl_did` stands for, or `None` when its trait is no check
    /// trait. The declaration of a check trait lists `CanUseComponent` among its supertraits, or
    /// `IsProviderFor` over a parameter of its own for the component, as a table with
    /// `#[check_providers]` gives it. A component's provider trait names its component there, so an
    /// ordinary impl of a provider is no check.
    ///
    /// A trait of the program's own can list `CanUseComponent` more than once. The check is then of
    /// the component that comes first.
    fn check_impl_of(&self, impl_did: DefId) -> Option<CheckImpl>;
}

/// Telling whether the wiring of an entry conflicts with itself.
#[cgp_component(RepeatedWiringRecognizer)]
#[prefix(@cargo_cgp.check_tables in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeRepeatedWiring {
    /// Whether two entries of this crate at least wire the component that the check impl `impl_did`
    /// checks, for the context that it checks. Keys and contexts count when some types make them
    /// equal, as `KeyedComponent<I>` and `KeyedComponent<u8>` are for one `I`. The compiler rejects
    /// such entries, so the wiring has an error of its own.
    ///
    /// An entry for every key, such as one that joins a namespace, does not count. An impl that is
    /// no check gives `false`.
    fn is_wired_twice(&self, impl_did: DefId) -> bool;
}
