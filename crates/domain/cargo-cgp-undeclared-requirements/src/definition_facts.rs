//! What the decisions on an undeclared requirement or abstract type ask of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{HasDefIdType, HasObligationType, HasSpanType, HasTyType};
use cgp::prelude::*;

/// What a decision reads of a definition and of a trait, over the context's types.
#[cgp_module(HasDefinitionTypes)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasObligationType.Obligation)]
pub mod definition_types {
    use cargo_cgp_byte_range::ByteRange;

    use super::{HasDefIdType, HasObligationType, HasTyType};

    /// A trait impl that declares the parameter `__Context__`, by its places in the source.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ContextParamImpl {
        /// The impl.
        pub impl_did: DefId,
        /// The whole impl.
        pub range: ByteRange,
        /// The parameter, which stands at the call of the macro that wrote it, or in the source of
        /// an impl by hand.
        pub context_param: ByteRange,
        /// The body of each method.
        pub method_bodies: Vec<ByteRange>,
    }

    /// A trait bound that comes with a trait, for the types that an impl gives the trait.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TraitRequirement {
        /// The bound.
        pub obligation: Obligation,
        /// The trait that it asks for.
        pub trait_did: DefId,
        /// The type that it is on.
        pub bounded: Ty,
    }

    /// An impl or a trait around a place.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ItemAround {
        /// An impl, of a trait or of a type's own methods.
        Impl(DefId),
        /// A trait.
        Trait(DefId),
    }
}

/// Listing the impls with the parameter that CGP's macros give a context.
#[cgp_component(ContextParamImplLister)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasDefinitionTypes.ContextParamImpl)]
pub trait CanListContextParamImpls {
    /// Every trait impl of this crate that declares a type parameter named `__Context__`, whoever
    /// wrote it, in the order in which the items of the expanded program stand.
    fn context_param_impls(&self) -> Vec<ContextParamImpl>;
}

/// Listing what a trait requires of an impl.
#[cgp_component(TraitRequirementLister)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasDefinitionTypes.TraitRequirement)]
pub trait CanListTraitRequirements {
    /// The trait bounds that come with the trait of the impl `impl_did`, written over the
    /// parameters of the impl: its supertraits, the bounds on its parameters and in its `where`
    /// clause, on whatever type, and those that the compiler adds, such as `Sized` on a parameter
    /// and the trait itself on the type of the impl. The constraint on an associated type, such as
    /// `Error = String`, is left out, and so is a bound on a type that the trait itself declares.
    ///
    /// The bounds that the trait declares stand in the order of its declaration, and one that it
    /// has twice is listed twice. In the provider trait of a component, the bounds of the
    /// component's `where` clause come first, then its supertraits, those of `#[extend]`, and those
    /// of `#[use_type]`.
    ///
    /// Precondition: `impl_did` is the impl of a trait.
    fn trait_requirements(&self, impl_did: DefId) -> Vec<TraitRequirement>;
}

/// Writing a bound on the context.
#[cgp_component(ContextBoundPrinter)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasObligationType.Obligation, HasTyType.Ty)]
pub trait CanPrintContextBound {
    /// The trait of `obligation` with its arguments, as a bound writes it: `TagFor<u32>`. Each
    /// `context` among the arguments reads as `Self`. The trait has the name `name` where one is
    /// given.
    ///
    /// A lifetime with a name is written wherever a declaration needs it: in the `for<'a>` of a
    /// bound over every lifetime, or of a function pointer, and at a reference or a trait object.
    /// One that a trait object binds itself is left out.
    ///
    /// Every other name is without its path. A definition of another crate has the name on the
    /// shortest public path to it, which a re-export can change, whatever name the program imports
    /// it by. Arguments at the end are left out where they equal the defaults of their parameters.
    fn print_context_bound(
        &self,
        obligation: Obligation,
        context: Ty,
        name: Option<&str>,
    ) -> String;
}

/// Telling whether an attribute can hold a bound as it is written.
#[cgp_component(BoundDeclarationChecker)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasObligationType.Obligation, HasDefIdType.DefId)]
pub trait CanCheckBoundDeclaration {
    /// Whether the text that [`CanPrintContextBound`] gives `obligation` compiles as an argument of
    /// `#[uses(…)]` on the impl `impl_did`, as far as its trait and its lifetimes decide. It does
    /// not in these cases:
    ///
    /// - The trait is one of the `Fn` family, or of the `AsyncFn` one, whose arguments the text
    ///   writes in angle brackets.
    /// - The impl has no name for a lifetime of the bound, as for the one of `Keeper<'_, K>`.
    /// - A `for<'b>` of the bound gives a lifetime a name that is taken around it, by the impl or
    ///   by another `for<'b>`.
    ///
    /// Whether the names of the traits and types are in scope there is not answered.
    fn is_declarable(&self, obligation: Obligation, impl_did: DefId) -> bool;
}

/// Listing what a bound names.
#[cgp_component(NamedItemLister)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasObligationType.Obligation, HasDefIdType.DefId)]
pub trait CanListNamedItems {
    /// The trait of `obligation`, and then the structs, enums, unions, and traits that its
    /// arguments name, each with the name that [`CanPrintContextBound`] writes for it. The trait
    /// has the name `name` where one is given. One that is named twice is listed twice.
    fn named_items(&self, obligation: Obligation, name: Option<&str>) -> Vec<(String, DefId)>;
}

/// A bound as the compiler's errors write it, in each of the two forms that they have for one, with
/// the types that need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorBound {
    /// The whole bound, `__Context__: HasName`.
    pub bound: String,
    /// Its trait with the arguments alone, `HasName`.
    pub trait_path: String,
    /// The types that the trait gives, `<__Context__ as cgp::prelude::HasErrorType>::Error`. A type
    /// that takes arguments of its own is left out, and so are those of a bound over every
    /// lifetime.
    pub types: Vec<String>,
}

/// Writing a bound as the compiler's errors do.
#[cgp_component(ErrorBoundPrinter)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasObligationType.Obligation, HasDefIdType.DefId)]
pub trait CanPrintErrorBounds {
    /// The bounds that hold in `definition` once it declares `obligation`, on the type that it is
    /// on: `obligation` itself, and one for each supertrait, however far up.
    ///
    /// Each is written as an error on it is, with the path of a trait whose name is not the only
    /// one, and shortened in the same way where it is too long for the output. Two long bounds can
    /// therefore read alike. The compiler can write an associated type as the type that it stands
    /// for, so a bound with one that `definition` settles is listed in both forms.
    fn error_bounds(&self, obligation: Obligation, definition: DefId) -> Vec<ErrorBound>;
}

/// Finding the traits and impls around a place.
#[cgp_component(ItemsAroundLister)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasDefinitionTypes.ItemAround)]
pub trait CanListItemsAround {
    /// The traits and impls of this crate that hold `caret`, the traits first. Several can hold one
    /// place, since a macro can copy what the program writes into more than one item.
    ///
    /// A trait holds a place in a function, type, or constant that it declares. An impl holds one
    /// in such an item too, and the place of a name in the trait that it is for, in a bound on its
    /// parameters, or in its `where` clause. So a name in a bound that a trait has on itself is in
    /// no trait, and in each impl that a macro copied the bound into.
    /// A name that a macro writes stands at the call of the macro.
    ///
    /// An item with another one of the list inside it is left out, such as the impl around a
    /// provider that stands in the body of its method. The inner item cannot use the parameters of
    /// the outer one.
    ///
    /// The answer reads the program's source alone, so it can be asked while the compiler still
    /// works out the item.
    fn items_around(&self, caret: Span) -> Vec<ItemAround>;
}

/// Listing the impls of a trait that stand under no type.
#[cgp_component(BlanketImplLister)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListBlanketImpls {
    /// The impls of the trait `trait_did`, in this crate and others, for a type parameter, or for
    /// an associated type of another type, such as `<u8 as Add>::Output`, whatever type that is.
    fn blanket_impls(&self, trait_did: DefId) -> Vec<DefId>;
}

/// Listing the types of a trait.
#[cgp_component(AssociatedTypeLister)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListAssociatedTypes {
    /// The names of the associated types that the trait `trait_did` declares itself, in the order
    /// of the declaration. The type without a name that the compiler gives the trait for a method
    /// that returns an `impl Trait` or is an `async fn` is left out.
    fn associated_types(&self, trait_did: DefId) -> Vec<String>;
}

/// Finding traits by a type that they declare.
#[cgp_component(TraitSearcher)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanSearchTraits {
    /// The traits, in this crate and others, that declare an associated type named `name`.
    fn traits_with_type(&self, name: &str) -> Vec<DefId>;
}

/// Reading the trait that a path goes through.
#[cgp_component(PathTraitReader)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId)]
pub trait CanReadPathTrait {
    /// The trait of the path whose last name is at `caret`: `Trait` in `<Self as Trait>::Name`,
    /// whether or not it declares an item of that name, and whatever name the path gives it.
    /// `None` when no path of this crate ends there, or when the name before does not stand for a
    /// trait.
    ///
    /// A macro can copy a path into more than one item. The first one that goes through a trait
    /// decides then.
    fn trait_of_path(&self, caret: Span) -> Option<DefId>;
}

/// Finding the names of an item that nothing declares.
#[cgp_component(BareTypeLister)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListBareTypes {
    /// The places where the trait or impl `item` writes `name` as a type, by itself and without
    /// arguments, and name resolution found nothing of that name.
    ///
    /// The whole item is read, with its header, its bounds, and the bodies of its functions. An
    /// item inside such a body is not, since it cannot use the parameters of `item`.
    ///
    /// Precondition: `item` is of this crate.
    fn bare_types(&self, item: DefId, name: &str) -> Vec<ByteRange>;
}

/// Reading what the program has before a place.
#[cgp_component(PrecedingTextReader)]
#[prefix(@cargo_cgp.undeclared_requirements in DefaultNamespace)]
#[use_type(HasSpanType.Span)]
pub trait CanReadPrecedingText {
    /// The text of the file from its start up to `span`, or `None` when the source is not at hand.
    fn text_before(&self, span: Span) -> Option<String>;
}
