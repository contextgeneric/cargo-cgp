//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_bounds::{
    BoundPrinter, BoundPrinterComponent, DispatchedOwner, DispatchedOwnerFinder,
    DispatchedOwnerFinderComponent, DynProvider, DynProviderReader, DynProviderReaderComponent,
    DynTraitRecognizer, DynTraitRecognizerComponent, HasDispatchedOwnerType, HasDynProviderType,
};
use cargo_cgp_facts::{
    AbstractTypeReader, AbstractTypeReaderComponent, ConsumerTraitFinder,
    ConsumerTraitFinderComponent, DeadEndLookupRecognizer, DeadEndLookupRecognizerComponent,
    DefIdTypeProviderComponent, HasDefIdType, HasTraitRefType, HasTyType, ItemNamer,
    ItemNamerComponent, ProjectionResolver, ProjectionResolverComponent, SymbolDecoder,
    SymbolDecoderComponent, TraitRefTypeProviderComponent, TyPrinter, TyPrinterComponent,
    TyTypeProviderComponent, TypeNamer, TypeNamerComponent,
};
use cargo_cgp_partial::{
    HasPartialReadType, Marker, PartialKind, PartialMembers, PartialRead, PartialReader,
    PartialReaderComponent,
};
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A struct, by its name.
    Named(&'static str),
    /// The key of a component, which prints with its path.
    Key(&'static str),
    /// The builder of the struct of the name, with its one field `greeter` set.
    Builder(&'static str),
    /// The tag of a named field.
    Symbol(&'static str),
    /// The tag of a tuple's field.
    Index(usize),
    /// `UseDyn` over a tag, which is a name or, where there is none, a position.
    UseDyn(Option<&'static str>),
}

/// An obligation of a test's program: a type, a trait, and the first argument of the trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestBound {
    pub ty: TestTy,
    pub trait_name: &'static str,
    pub arg: Option<TestTy>,
}

/// A program, as lists.
#[derive(Default, HasField)]
pub struct TestFactCx {
    /// The traits that `#[derive_dyn]` generates.
    pub dyn_traits: Vec<&'static str>,
    /// The provider trait of each component, with its consumer trait.
    pub components: Vec<(&'static str, &'static str)>,
    /// The associated types that the program settles, each with the type that it stands for. A
    /// struct stands for itself.
    pub settled: Vec<(TestTy, TestTy)>,
    /// The types that a resolution leaves open.
    pub open: Vec<TestTy>,
    /// The traits that declare an abstract type, each with its key.
    pub abstract_types: Vec<(&'static str, TestTy)>,
    /// The types on which a lookup in a table is a dead-end.
    pub dead_ends: Vec<TestTy>,
    /// The traits whose obligations are the steps of a dispatch, each with what gives the type of
    /// the variant below it.
    pub steps: Vec<(&'static str, DispatchedOwner<TestFactCx>)>,
}

/// The type `ty` as a message names it.
fn print(ty: TestTy) -> String {
    match ty {
        TestTy::Named(name) => name.to_owned(),
        TestTy::Key(name) => format!("keys::{name}"),
        other => format!("{other:?}"),
    }
}

/// The trait of `bound` with its argument.
fn print_trait(bound: TestBound) -> String {
    match bound.arg {
        Some(arg) => format!("{}<{}>", bound.trait_name, print(arg)),
        None => bound.trait_name.to_owned(),
    }
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasDynProviderType.{open DynProvider},
)]
impl DynProviderReader {
    fn dyn_provider(&self, obligation: TraitRef) -> Option<DynProvider> {
        let TestTy::UseDyn(name) = obligation.ty else {
            return None;
        };
        Some(DynProvider {
            provider_trait: obligation.trait_name,
            tag: name.map_or(TestTy::Index(0), TestTy::Symbol),
            context: obligation.arg?,
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTraitRefType.{TraitRef = TestBound})]
impl DynTraitRecognizer {
    fn is_generated_dyn_trait(
        &self,
        #[implicit] dyn_traits: &Vec<&'static str>,
        bound: TraitRef,
    ) -> bool {
        dyn_traits.contains(&bound.trait_name)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasPartialReadType.{open PartialRead})]
impl PartialReader {
    fn read_partial(&self, ty: Ty) -> Option<PartialRead> {
        let TestTy::Builder(target) = ty else {
            return None;
        };
        Some(PartialRead {
            kind: PartialKind::Builder,
            target: TestTy::Named(target),
            members: PartialMembers(vec![("greeter".to_owned(), Marker::Present)]),
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SymbolDecoder {
    fn decode_symbol(&self, ty: Ty) -> Option<String> {
        match ty {
            TestTy::Symbol(name) => Some(name.to_owned()),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ConsumerTraitFinder {
    fn consumer_trait_of(
        &self,
        #[implicit] components: &Vec<(&'static str, &'static str)>,
        provider_did: DefId,
        _skip: Option<DefId>,
    ) -> Option<DefId> {
        let mut components = components.iter();
        components
            .find(|(provider_trait, _)| *provider_trait == provider_did)
            .map(|&(_, consumer)| consumer)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        item.to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        print(ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTraitRefType.{TraitRef = TestBound})]
impl BoundPrinter {
    fn print_bound(&self, bound: TraitRef) -> String {
        format!("{}: {}", print(bound.ty), print_trait(bound))
    }

    fn print_bound_trait(&self, bound: TraitRef) -> String {
        print_trait(bound)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        match ty {
            TestTy::Named(name) | TestTy::Key(name) => Some(name.to_owned()),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ProjectionResolver {
    fn resolve_projection(
        &self,
        #[implicit] settled: &Vec<(TestTy, TestTy)>,
        #[implicit] open: &Vec<TestTy>,
        ty: Ty,
    ) -> Option<Ty> {
        if open.contains(&ty) {
            return None;
        }
        let found = settled.iter().find(|(alias, _)| *alias == ty);
        Some(found.map_or(ty, |&(_, resolved)| resolved))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl AbstractTypeReader {
    fn abstract_type_key(
        &self,
        #[implicit] abstract_types: &Vec<(&'static str, TestTy)>,
        trait_did: DefId,
    ) -> Option<Ty> {
        let mut types = abstract_types.iter();
        types
            .find(|(name, _)| *name == trait_did)
            .map(|&(_, key)| key)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasTraitRefType.{TraitRef = TestBound})]
impl DeadEndLookupRecognizer {
    fn is_dead_end_lookup(
        &self,
        #[implicit] dead_ends: &Vec<TestTy>,
        bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
    ) -> bool {
        bound.trait_name == "DelegateComponent" && dead_ends.contains(&bound.ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasDispatchedOwnerType.{open DispatchedOwner},
)]
impl DispatchedOwnerFinder {
    fn dispatched_owner(
        &self,
        #[implicit] steps: &Vec<(&'static str, DispatchedOwner)>,
        _bound: TraitRef,
        parent: TraitRef,
    ) -> Option<DispatchedOwner> {
        let mut steps = steps.iter();
        steps
            .find(|(step, _)| *step == parent.trait_name)
            .map(|&(_, owner)| owner)
    }
}

delegate_components! {
    TestFactCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<TestTy>,
        TraitRefTypeProviderComponent: UseType<TestBound>,
        [
            DynProviderReaderComponent,
            DynTraitRecognizerComponent,
            PartialReaderComponent,
            SymbolDecoderComponent,
            ConsumerTraitFinderComponent,
            ItemNamerComponent,
            TyPrinterComponent,
            BoundPrinterComponent,
            TypeNamerComponent,
            ProjectionResolverComponent,
            AbstractTypeReaderComponent,
            DeadEndLookupRecognizerComponent,
            DispatchedOwnerFinderComponent,
        ]: AnswerFromLists,
    }
}
