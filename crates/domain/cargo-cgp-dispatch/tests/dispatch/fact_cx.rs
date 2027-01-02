//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_bounds::DispatchedOwnerFinderComponent;
use cargo_cgp_dispatch::{
    AutoDispatchRecognizer, AutoDispatchRecognizerComponent, FirstPayloadReader,
    FirstPayloadReaderComponent, LocalPayloadRecognizer, LocalPayloadRecognizerComponent,
    PayloadImplFinder, PayloadImplFinderComponent, SearchDispatchedOwner, UseContextRecognizer,
    UseContextRecognizerComponent, VariantChecker, VariantCheckerComponent,
};
use cargo_cgp_facts::{
    BoundParts, BoundPartsReader, BoundPartsReaderComponent, ComponentKeyReader,
    ComponentKeyReaderComponent, ConsumerTraitFinder, ConsumerTraitFinderComponent,
    DefIdTypeProviderComponent, DispatchStepReader, DispatchStepReaderComponent,
    DispatchWalkReader, DispatchWalkReaderComponent, HasBoundPartsType, HasDefIdType,
    HasObligationType, HasTraitRefType, HasTyType, ImplObligationReader,
    ImplObligationReaderComponent, LocalTypeRecognizer, LocalTypeRecognizerComponent,
    NilRecognizer, NilRecognizerComponent, ObligationBuilder, ObligationBuilderComponent,
    ObligationTypeProviderComponent, OwnerImplFinder, OwnerImplFinderComponent, ProjectionResolver,
    ProjectionResolverComponent, ProviderContextReader, ProviderContextReaderComponent,
    TableLookupRecognizer, TableLookupRecognizerComponent, TraitNamer, TraitNamerComponent,
    TraitRefReader, TraitRefReaderComponent, TraitRefTypeProviderComponent, TyPrinter,
    TyPrinterComponent, TyTypeProviderComponent,
};
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A type, by its name.
    Named(&'static str),
    /// `UseContext`.
    UseContext,
    /// The variants that a walk has left, by the first of them and its payload, which is `Nil` for
    /// a variant without a field.
    Variants(&'static str, &'static str),
}

/// A bound of a test's program, which is an obligation too: a type, a trait, and the context that a
/// provider trait takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestBound {
    pub ty: TestTy,
    pub trait_name: &'static str,
    pub context: Option<TestTy>,
}

/// The bound that `ty` implements `trait_name`, a trait that takes no context.
pub fn bound(ty: TestTy, trait_name: &'static str) -> TestBound {
    TestBound {
        ty,
        trait_name,
        context: None,
    }
}

/// The bound that `ty` implements the provider trait `trait_name` for `context`.
pub fn provides(ty: TestTy, trait_name: &'static str, context: TestTy) -> TestBound {
    TestBound {
        context: Some(context),
        ..bound(ty, trait_name)
    }
}

/// A program, as lists.
#[derive(Default, HasField)]
pub struct TestFactCx {
    /// The walks that a dispatch macro generates.
    pub walks: Vec<&'static str>,
    /// The traits that `#[cgp_auto_dispatch]` dispatches.
    pub auto_dispatched: Vec<&'static str>,
    /// The provider trait of each component, with its consumer trait where it has one.
    pub components: Vec<(&'static str, Option<&'static str>)>,
    /// The obligations that an impl is for, each with the bounds of the impl.
    pub impl_bounds: Vec<(TestBound, Vec<TestBound>)>,
    /// The trait of the entries of a table, where the program has one.
    pub lookups: Vec<&'static str>,
    /// The types that the program defines.
    pub local: Vec<&'static str>,
    /// The impls that are written for a type: the trait and the type.
    pub impls: Vec<(&'static str, &'static str)>,
    /// The variants of the enums: the enum and the variant.
    pub variants: Vec<(&'static str, &'static str)>,
    /// The enums whose first variant holds one value: the enum and the type of the value.
    pub firsts: Vec<(&'static str, &'static str)>,
    /// The associated types that the program settles: the name of one and what it stands for.
    pub settled: Vec<(&'static str, &'static str)>,
    /// The associated types that the program leaves open.
    pub open: Vec<&'static str>,
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasBoundPartsType.{open BoundParts},
)]
impl BoundPartsReader {
    fn bound_parts(&self, bound: TraitRef) -> BoundParts {
        BoundParts {
            trait_did: bound.trait_name,
            owner: bound.ty,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl DispatchWalkReader {
    fn dispatch_walk_method(
        &self,
        #[implicit] walks: &Vec<&'static str>,
        trait_did: DefId,
    ) -> Option<String> {
        walks.contains(&trait_did).then(|| "area".to_owned())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl AutoDispatchRecognizer {
    fn is_auto_dispatch_trait(
        &self,
        #[implicit] auto_dispatched: &Vec<&'static str>,
        trait_did: DefId,
    ) -> bool {
        auto_dispatched.contains(&trait_did)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl UseContextRecognizer {
    fn is_use_context(&self, ty: Ty) -> bool {
        ty == TestTy::UseContext
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl ComponentKeyReader {
    fn component_key_of(
        &self,
        #[implicit] components: &Vec<(&'static str, Option<&'static str>)>,
        trait_did: DefId,
    ) -> Option<Ty> {
        let mut components = components.iter();
        components
            .find(|(provider_trait, _)| *provider_trait == trait_did)
            .map(|_| TestTy::Named("Key"))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ConsumerTraitFinder {
    fn consumer_trait_of(
        &self,
        #[implicit] components: &Vec<(&'static str, Option<&'static str>)>,
        provider_did: DefId,
        _skip: Option<DefId>,
    ) -> Option<DefId> {
        let mut components = components.iter();
        components
            .find(|(provider_trait, _)| *provider_trait == provider_did)
            .and_then(|&(_, consumer)| consumer)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasTraitRefType.{TraitRef = TestBound})]
impl ProviderContextReader {
    fn provider_context(&self, bound: TraitRef) -> Option<Ty> {
        bound.context
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasTraitRefType.{TraitRef = TestBound},
    HasObligationType.{Obligation = TestBound},
)]
impl ObligationBuilder {
    fn obligation_of(&self, bound: TraitRef) -> Obligation {
        bound
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasTraitRefType.{TraitRef = TestBound},
    HasObligationType.{Obligation = TestBound},
)]
impl TraitRefReader {
    fn trait_ref_of(&self, obligation: Obligation) -> TraitRef {
        obligation
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl ImplObligationReader {
    fn impl_obligations(
        &self,
        #[implicit] impl_bounds: &Vec<(TestBound, Vec<TestBound>)>,
        obligation: Obligation,
    ) -> Option<Vec<Obligation>> {
        let mut impls = impl_bounds.iter();
        impls
            .find(|(header, _)| *header == obligation)
            .map(|(_, bounds)| bounds.clone())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TableLookupRecognizer {
    fn is_table_lookup(&self, #[implicit] lookups: &Vec<&'static str>, trait_did: DefId) -> bool {
        lookups.contains(&trait_did)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl LocalTypeRecognizer {
    fn is_local_type(&self, #[implicit] local: &Vec<&'static str>, ty: Ty) -> bool {
        local.iter().any(|name| ty == TestTy::Named(name))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl OwnerImplFinder {
    fn owner_has_impl_of(
        &self,
        #[implicit] impls: &Vec<(&'static str, &'static str)>,
        trait_did: DefId,
        owner: Ty,
    ) -> bool {
        let mut impls = impls.iter();
        impls.any(|&(found, ty)| {
            let own = match owner {
                TestTy::Named(name) => name == ty,
                TestTy::UseContext => ty == "UseContext",
                TestTy::Variants(..) => false,
            };
            found == trait_did && own
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl DispatchStepReader {
    fn dispatch_step_payload(&self, ty: Ty) -> Option<(String, Ty)> {
        match ty {
            TestTy::Variants(variant, payload) => {
                Some((variant.to_owned(), TestTy::Named(payload)))
            }
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl PayloadImplFinder {
    fn payload_has_impl_of(
        &self,
        #[implicit] impls: &Vec<(&'static str, &'static str)>,
        trait_did: DefId,
        payload: Ty,
    ) -> bool {
        let mut impls = impls.iter();
        impls.any(|(found, ty)| *found == trait_did && payload == TestTy::Named(ty))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl VariantChecker {
    fn declares_variant(
        &self,
        #[implicit] variants: &Vec<(&'static str, &'static str)>,
        ty: Ty,
        variant: &str,
    ) -> bool {
        let mut variants = variants.iter();
        variants.any(|(owner, name)| ty == TestTy::Named(owner) && *name == variant)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl FirstPayloadReader {
    fn first_payload(
        &self,
        #[implicit] firsts: &Vec<(&'static str, &'static str)>,
        ty: Ty,
    ) -> Option<Ty> {
        let mut firsts = firsts.iter();
        firsts
            .find(|(owner, _)| ty == TestTy::Named(owner))
            .map(|(_, payload)| TestTy::Named(payload))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ProjectionResolver {
    fn resolve_projection(
        &self,
        #[implicit] settled: &Vec<(&'static str, &'static str)>,
        #[implicit] open: &Vec<&'static str>,
        ty: Ty,
    ) -> Option<Ty> {
        if open.iter().any(|name| ty == TestTy::Named(name)) {
            return None;
        }
        let stands_for = settled.iter().find(|(name, _)| ty == TestTy::Named(name));
        Some(stands_for.map_or(ty, |(_, ty)| TestTy::Named(ty)))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl LocalPayloadRecognizer {
    fn is_local_payload(&self, #[implicit] local: &Vec<&'static str>, payload: Ty) -> bool {
        local.iter().any(|name| payload == TestTy::Named(name))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl NilRecognizer {
    fn is_nil(&self, ty: Ty) -> bool {
        ty == TestTy::Named("Nil")
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TraitNamer {
    fn trait_name(&self, trait_did: DefId) -> String {
        trait_did.to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        match ty {
            TestTy::Named(name) => name.to_owned(),
            other => format!("{other:?}"),
        }
    }
}

delegate_components! {
    TestFactCx {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.DefIdTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.TyTypeProviderComponent: UseType<TestTy>,
        @cargo_cgp.facts.types.TraitRefTypeProviderComponent: UseType<TestBound>,
        @cargo_cgp.facts.types.ObligationTypeProviderComponent: UseType<TestBound>,
        @cargo_cgp.dispatch: AnswerFromLists,
        DispatchedOwnerFinderComponent: SearchDispatchedOwner,
        [
            BoundPartsReaderComponent,
            DispatchWalkReaderComponent,
            ComponentKeyReaderComponent,
            ConsumerTraitFinderComponent,
            ProviderContextReaderComponent,
            ObligationBuilderComponent,
            TraitRefReaderComponent,
            ImplObligationReaderComponent,
            LocalTypeRecognizerComponent,
            TableLookupRecognizerComponent,
            OwnerImplFinderComponent,
            DispatchStepReaderComponent,
            ProjectionResolverComponent,
            NilRecognizerComponent,
            TraitNamerComponent,
            TyPrinterComponent,
        ]: AnswerFromLists,
    }
}
