//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_cause::LeafTypeProviderComponent;
use cargo_cgp_facts::{
    BoundParts, BoundPartsReader, BoundPartsReaderComponent, ComponentKeyReader,
    ComponentKeyReaderComponent, ComponentParamsReader, ComponentParamsReaderComponent,
    ConsumerTraitFinder, ConsumerTraitFinderComponent, DefIdTypeProviderComponent,
    HasBoundPartsType, HasDefIdType, HasObligationType, HasTraitRefType, HasTyType,
    HasWiringEntryType, ItemNamer, ItemNamerComponent, JoinedDelegateReaderComponent,
    KeyDescriberComponent, NilRecognizerComponent, ObligationTypeProviderComponent,
    OwnerImplFinder, OwnerImplFinderComponent, PathSplitterComponent,
    TraitRefTypeProviderComponent, TyPrinterComponent, TyRenderer, TyRendererComponent,
    TyTypeProviderComponent, TypeNamerComponent, WiringEntry, WiringEntryLister,
    WiringEntryListerComponent,
};
use cargo_cgp_providers::{
    AdapterReader, AdapterReaderComponent, BlanketDeadEndRecognizer,
    BlanketDeadEndRecognizerComponent, CoreProvider, CoreProviderReader,
    CoreProviderReaderComponent, DispatchLookupRecognizer, DispatchLookupRecognizerComponent,
    HasProviderSlotType, HasUnmetLookupType, ImplMatcher, ImplMatcherComponent, JudgeEachArgument,
    KeyMatcher, KeyMatcherComponent, NotAProvider, OtherArgumentsFinderComponent,
    ProvidedTraitFinder, ProvidedTraitFinderComponent, ProviderForImplFinder,
    ProviderForImplFinderComponent, ProviderForOtherArguments, ProviderRequirementReader,
    ProviderRequirementReaderComponent, ProviderSlot, ProviderSlotReader,
    ProviderSlotReaderComponent, SlotChecker, SlotCheckerComponent, TraitNamer,
    TraitNamerComponent, UnmetLookup, UnmetLookupReader, UnmetLookupReaderComponent,
    WiringWithoutProviderFor, WrittenDelegateReader, WrittenDelegateReaderComponent,
};
use cargo_cgp_wiring::{
    MissingDispatchEntry, MissingRedirectWiring, MissingWiring, NamespaceJoinReaderComponent,
    PathRendererComponent, RegisteredPathFinderComponent, SegmentComparerComponent,
};
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A struct, by its name.
    Named(&'static str),
    /// The struct of the first name with the struct of the second as its argument.
    Applied(&'static str, &'static str),
    /// A path of one segment.
    Path(&'static str),
    /// A type parameter. As a key, it stands for every key, and an argument that is one in an impl
    /// is any type.
    Param,
    /// A lifetime, which is no type, among the arguments of a trait.
    Lifetime,
}

/// A requirement that a test's program does not meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestRequirement {
    /// `IsProviderFor` on the type, for the component.
    ProviderFor(TestTy, TestTy),
    /// A requirement of another trait.
    Ordinary,
}

/// An obligation of a test's program: a type, a trait, and the arguments of the trait. It holds a
/// type that is not known where one is a parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestBound {
    pub ty: TestTy,
    pub trait_name: &'static str,
    pub args: &'static [TestTy],
}

/// A component of a test's program.
#[derive(Debug, Clone)]
pub struct TestComponent {
    /// The provider trait.
    pub provider_trait: &'static str,
    /// The consumer trait, which a provider trait that the program wrote by hand lacks.
    pub consumer_trait: Option<&'static str>,
    /// The names of the parameters of the provider trait after the provider, the context included.
    pub params: &'static [&'static str],
}

/// The causes that a lookup can be, those of `cargo-cgp-wiring` and of this crate.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum TestLeaf {
    MissingWiring(MissingWiring),
    MissingRedirectWiring(MissingRedirectWiring),
    MissingDispatchEntry(MissingDispatchEntry),
    NotAProvider(NotAProvider),
    ProviderForOtherArguments(ProviderForOtherArguments),
    WiringWithoutProviderFor(WiringWithoutProviderFor),
}

/// The trait of a lookup in a wiring table.
pub const LOOKUP_TRAIT: &str = "DelegateComponent";

/// The impl of an entry that a macro wrote. Any other is named after the provider that it maps its
/// key to, and the program wrote it.
pub const MACRO: &str = "macro";

/// A program, as lists.
#[derive(Default, HasField)]
pub struct TestFactCx {
    /// The entries of the wiring tables.
    pub entries: Vec<WiringEntry<TestFactCx>>,
    /// The impls of `IsProviderFor`, each with its type and its key.
    pub provider_for: Vec<(TestTy, TestTy)>,
    /// The components, whose keys are named after their provider traits.
    pub components: Vec<TestComponent>,
    /// The impls of the traits, each with a name and what it implements.
    pub impls: Vec<(&'static str, TestBound)>,
    /// The adapters to each provider trait, one for each impl that makes one.
    pub adapters: Vec<(&'static str, &'static str)>,
    /// The ordinary traits that take one parameter.
    pub ordinary_traits: Vec<&'static str>,
}

impl TestFactCx {
    /// The impl named `impl_did`.
    fn impl_named(&self, impl_did: &str) -> TestBound {
        let found = self.impls.iter().find(|(name, _)| *name == impl_did);
        found.expect("the program has the impl").1
    }

    /// Whether an impl makes `ty` implement the trait `trait_name` for `args`.
    fn implements(&self, ty: TestTy, trait_name: &str, args: &[TestTy]) -> bool {
        self.impls.iter().any(|(_, bound)| {
            bound.trait_name == trait_name
                && takes(bound.ty, ty)
                && bound.args.len() == args.len()
                && bound
                    .args
                    .iter()
                    .zip(args)
                    .all(|(&written, &arg)| takes(written, arg))
        })
    }

    /// Whether an impl of the trait `trait_name` is written for `ty`, for any arguments.
    fn has_impl(&self, ty: TestTy, trait_name: &str) -> bool {
        let mut impls = self.impls.iter();
        impls.any(|(_, bound)| bound.trait_name == trait_name && bound.ty == ty)
    }

    /// The component whose provider trait is `provider_trait`.
    fn component(&self, provider_trait: &str) -> Option<&TestComponent> {
        let mut components = self.components.iter();
        components.find(|component| component.provider_trait == provider_trait)
    }
}

/// The type `ty` as a message names it.
pub fn render(ty: TestTy) -> String {
    match ty {
        TestTy::Named(name) => name.to_owned(),
        TestTy::Applied(name, arg) => format!("{name}<{arg}>"),
        TestTy::Path(segment) => format!("PathCons<{segment}>"),
        TestTy::Param => "_".to_owned(),
        TestTy::Lifetime => "'_".to_owned(),
    }
}

/// Whether an impl for `key` covers `component`.
fn covers(key: TestTy, component: TestTy) -> bool {
    key == component || key == TestTy::Param
}

/// The adapter of the tests that CGP's prelude exports.
pub const PRELUDE_ADAPTER: &str = "InPrelude";

/// Whether an impl that takes `written` accepts `ty` there.
fn takes(written: TestTy, ty: TestTy) -> bool {
    written == ty || written == TestTy::Param
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasWiringEntryType.{open WiringEntry})]
impl WiringEntryLister {
    fn wiring_entries(
        &self,
        #[implicit] entries: &Vec<WiringEntry>,
        table: Ty,
    ) -> Vec<WiringEntry> {
        entries
            .iter()
            .filter(|entry| entry.table == table)
            .cloned()
            .collect()
    }

    fn local_wiring_entries(&self, #[implicit] entries: &Vec<WiringEntry>) -> Vec<WiringEntry> {
        entries.clone()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyRenderer {
    fn render_ty(&self, ty: Ty) -> String {
        render(ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasObligationType.{Obligation = TestRequirement}, HasTyType.{Ty = TestTy})]
impl ProviderRequirementReader {
    fn provider_requirement(&self, requirement: Obligation) -> Option<(Ty, Ty)> {
        match requirement {
            TestRequirement::ProviderFor(owner, component) => Some((owner, component)),
            TestRequirement::Ordinary => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ProviderForImplFinder {
    fn has_provider_for_impl(
        &self,
        #[implicit] provider_for: &Vec<(TestTy, TestTy)>,
        table: Ty,
        component: Ty,
    ) -> bool {
        provider_for
            .iter()
            .any(|&(ty, key)| ty == table && covers(key, component))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl KeyMatcher {
    fn key_covers(&self, key: Ty, component: Ty) -> bool {
        covers(key, component)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl WrittenDelegateReader {
    fn written_delegate(&self, impl_did: DefId) -> Option<Ty> {
        (impl_did != MACRO).then_some(TestTy::Named(impl_did))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        item.to_owned()
    }
}

/// The name of a component's key, by the provider trait. It lives as long as the test does.
fn key_name(provider_trait: &str) -> &'static str {
    format!("{provider_trait}Component").leak()
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl ComponentKeyReader for TestFactCx {
    fn component_key_of(&self, trait_did: DefId) -> Option<Ty> {
        self.component(trait_did)
            .map(|component| TestTy::Named(key_name(component.provider_trait)))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasProviderSlotType.{open ProviderSlot},
)]
impl ProviderSlotReader {
    fn provider_slot(&self, obligation: TraitRef) -> Option<ProviderSlot> {
        let TestBound {
            ty,
            trait_name,
            args,
        } = obligation;
        if args.contains(&TestTy::Param) {
            return None;
        }
        Some(ProviderSlot {
            obligation,
            provider_trait: trait_name,
            provider: ty,
            context: args.iter().copied().find(|arg| *arg != TestTy::Lifetime),
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasProviderSlotType.{open ProviderSlot},
)]
impl ImplMatcher for TestFactCx {
    fn own_impls(&self, slot: &ProviderSlot) -> Vec<DefId> {
        // An impl for another instance of the provider's struct is one of its own too.
        let struct_name = |ty: TestTy| render(ty).split('<').next().map(str::to_owned);
        self.impls
            .iter()
            .filter(|(_, bound)| {
                bound.trait_name == slot.provider_trait
                    && struct_name(bound.ty) == struct_name(slot.provider)
            })
            .map(|(name, _)| *name)
            .collect()
    }

    fn slot_arguments(&self, slot: &ProviderSlot) -> Vec<(usize, Ty)> {
        let args = slot.obligation.args.iter().copied();
        (1..)
            .zip(args)
            .filter(|(_, arg)| *arg != TestTy::Lifetime)
            .collect()
    }

    fn accepts(&self, impl_did: DefId, position: usize, ty: Ty) -> bool {
        let bound = self.impl_named(impl_did);
        let written = match position {
            0 => bound.ty,
            _ => bound.args[position - 1],
        };
        takes(written, ty)
    }

    fn written_argument(&self, impl_did: DefId, position: usize) -> String {
        render(self.impl_named(impl_did).args[position - 1])
    }

    fn parameter_name(&self, trait_did: DefId, position: usize) -> String {
        let component = self.component(trait_did);
        component.expect("the trait is a component's").params[position - 1].to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl AdapterReader {
    fn adapters_to(
        &self,
        #[implicit] adapters: &Vec<(&'static str, &'static str)>,
        provider_trait: DefId,
    ) -> Vec<DefId> {
        adapters
            .iter()
            .filter(|(trait_name, _)| *trait_name == provider_trait)
            .map(|(_, adapter)| *adapter)
            .collect()
    }

    fn is_adapted_by(&self, ty: Ty, adapter: DefId) -> bool {
        matches!(ty, TestTy::Named(name) | TestTy::Applied(name, _) if name == adapter)
    }

    fn adapted(&self, adapter: DefId, provider: Ty) -> Ty {
        match provider {
            TestTy::Named(name) => TestTy::Applied(adapter, name),
            other => panic!("no test wraps {other:?}"),
        }
    }

    fn adapter_import(&self, adapter: DefId) -> Option<String> {
        (adapter != PRELUDE_ADAPTER).then(|| format!("crate::{adapter}"))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasProviderSlotType.{open ProviderSlot},
)]
impl SlotChecker for TestFactCx {
    fn serves(&self, slot: &ProviderSlot, provider: Ty) -> bool {
        self.implements(provider, slot.provider_trait, slot.obligation.args)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl ProvidedTraitFinder for TestFactCx {
    fn traits_with_one_parameter(&self) -> Vec<DefId> {
        let components = self.components.iter();
        let of_components = components
            .filter(|component| component.params.len() == 1)
            .map(|component| component.provider_trait);
        let ordinary = self.ordinary_traits.iter().copied();
        ordinary.chain(of_components).collect()
    }

    fn provides(&self, provider: Ty, trait_did: DefId, context: Ty) -> bool {
        self.implements(provider, trait_did, &[context])
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl CoreProviderReader for TestFactCx {
    fn core_provider(&self, ty: Ty) -> Option<CoreProvider> {
        match ty {
            TestTy::Applied("UseField", _) => Some(CoreProvider::UseField),
            TestTy::Applied("UseDelegate", _) => Some(CoreProvider::UseDelegate),
            TestTy::Named("UseDispatch") => Some(CoreProvider::UseDispatch),
            TestTy::Applied("UseDyn", _) => Some(CoreProvider::UseDyn),
            _ => None,
        }
    }

    fn use_fields_for(&self, provider_trait: DefId) -> Option<Ty> {
        let use_fields = TestTy::Named("UseFields");
        self.has_impl(use_fields, provider_trait)
            .then_some(use_fields)
    }

    fn has_redirect_impl(&self, provider_trait: DefId) -> bool {
        self.has_impl(TestTy::Named("RedirectLookup"), provider_trait)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ComponentParamsReader for TestFactCx {
    fn component_params(&self, key: Ty) -> Vec<String> {
        let mut components = self.components.iter();
        let component =
            components.find(|component| TestTy::Named(key_name(component.provider_trait)) == key);
        let params = component.map_or(&[] as &[&str], |component| component.params);
        // The context comes first, after any lifetime.
        let types = params.iter().filter(|param| !param.starts_with('\''));
        types.skip(1).map(|&param| param.to_owned()).collect()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ConsumerTraitFinder for TestFactCx {
    fn consumer_trait_of(&self, provider_did: DefId, skip: Option<DefId>) -> Option<DefId> {
        let consumer = self.component(provider_did)?.consumer_trait;
        consumer.filter(|&consumer| Some(consumer) != skip)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl OwnerImplFinder for TestFactCx {
    fn owner_has_impl_of(&self, trait_did: DefId, owner: Ty) -> bool {
        assert_eq!(
            trait_did, LOOKUP_TRAIT,
            "the entries of a table are asked for alone"
        );
        self.entries.iter().any(|entry| entry.table == owner)
    }
}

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
#[use_type(HasTyType.{Ty = TestTy}, HasTraitRefType.{TraitRef = TestBound})]
impl BlanketDeadEndRecognizer for TestFactCx {
    fn is_blanket_dead_end(&self, owner: Ty, parent: TraitRef) -> bool {
        parent.ty == owner && self.has_impl(owner, parent.trait_name)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasTraitRefType.{TraitRef = TestBound})]
impl DispatchLookupRecognizer {
    fn is_dispatch_lookup(&self, owner: Ty, parent: TraitRef) -> bool {
        matches!(parent.ty, TestTy::Applied(_, table) if TestTy::Named(table) == owner)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasUnmetLookupType.{open UnmetLookup},
)]
impl UnmetLookupReader {
    fn unmet_lookup(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
    ) -> Option<UnmetLookup> {
        (bound.trait_name == LOOKUP_TRAIT).then(|| UnmetLookup {
            lookup_trait: bound.trait_name,
            owner: bound.ty,
            key: bound.args[0],
            context,
            parent,
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTraitRefType.{TraitRef = TestBound})]
impl TraitNamer {
    fn trait_name(&self, obligation: TraitRef) -> String {
        obligation.trait_name.to_owned()
    }
}

delegate_components! {
    TestFactCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<TestTy>,
        ObligationTypeProviderComponent: UseType<TestRequirement>,
        TraitRefTypeProviderComponent: UseType<TestBound>,
        OtherArgumentsFinderComponent: JudgeEachArgument,
        LeafTypeProviderComponent: UseType<TestLeaf>,
        [
            WiringEntryListerComponent,
            TyRendererComponent,
            ProviderRequirementReaderComponent,
            ProviderForImplFinderComponent,
            KeyMatcherComponent,
            WrittenDelegateReaderComponent,
            ItemNamerComponent,
            ComponentKeyReaderComponent,
            ProviderSlotReaderComponent,
            ImplMatcherComponent,
            AdapterReaderComponent,
            SlotCheckerComponent,
            ProvidedTraitFinderComponent,
            CoreProviderReaderComponent,
            ComponentParamsReaderComponent,
            ConsumerTraitFinderComponent,
            OwnerImplFinderComponent,
            BoundPartsReaderComponent,
            BlanketDeadEndRecognizerComponent,
            DispatchLookupRecognizerComponent,
            UnmetLookupReaderComponent,
            TraitNamerComponent,
            KeyDescriberComponent,
            PathSplitterComponent,
            PathRendererComponent,
            SegmentComparerComponent,
            TypeNamerComponent,
            TyPrinterComponent,
            NilRecognizerComponent,
            NamespaceJoinReaderComponent,
            JoinedDelegateReaderComponent,
            RegisteredPathFinderComponent,
        ]: AnswerFromLists,
    }
}

/// The context that the tests ask about.
pub const APP: TestTy = TestTy::Named("App");

/// The entry of `App` for `key`, whose impl is `impl_did`.
pub fn entry(key: TestTy, impl_did: &'static str) -> WiringEntry<TestFactCx> {
    WiringEntry::<TestFactCx> {
        impl_did,
        table: APP,
        key,
    }
}
