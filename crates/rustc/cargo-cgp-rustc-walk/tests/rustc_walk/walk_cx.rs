//! The walk on the compiler's facts, where every requirement that ends a path is its own cause.

use cargo_cgp_bounds::Bound;
use cargo_cgp_cause::{HasLeafType, LeafTypeProviderComponent};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    BoundPartsReaderComponent, ComponentKeyReaderComponent, DataDeriveNamerComponent,
    DataTraitRecognizerComponent, DeriveCheckerComponent, DispatchStepReaderComponent,
    DispatchWalkReaderComponent, HasObligationType, HasProjectionMismatchType, HasTraitRefType,
    HasTyType, HoldsCheckerComponent, ImplObligationReaderComponent, NamespaceRecognizerComponent,
    NilRecognizerComponent, ObligationBuilderComponent, ProjectionMismatch,
    ProviderContextReaderComponent, ProviderTraitFinderComponent, RedirectRecognizerComponent,
    TableLookupRecognizerComponent, TraitRefReaderComponent, TyPrinterComponent,
};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_leaf_case::{
    FailedCheckExplainer, FailedCheckExplainerComponent, LeafCaseClassifier,
    LeafCaseClassifierComponent, OwnCauseFinder, OwnCauseFinderComponent,
};
use cargo_cgp_partial::PartialReaderComponent;
use cargo_cgp_rustc_components::{ReadConsumerBlanket, ReadProviderBlanket};
use cargo_cgp_rustc_data::ReadDeclaredKind;
use cargo_cgp_rustc_data_traits::{LookUpDerive, RecognizeByFieldCrates};
use cargo_cgp_rustc_dispatch_walks::{ReadFirstVariant, ReadWalkName};
use cargo_cgp_rustc_handle::{BindBound, ReadBoundParts, ReadContextArgument, RustcFactTypes};
use cargo_cgp_rustc_keys::{PrintErasedTy, RecognizeRedirectLookup};
use cargo_cgp_rustc_labels::{LabelByTrait, RenderTraitGenerics};
use cargo_cgp_rustc_misdirected_impls::ReadMisdirectedClauses;
use cargo_cgp_rustc_namespaces::RecognizeNamespaceByImpls;
use cargo_cgp_rustc_partial::ReadPresenceMarkers;
use cargo_cgp_rustc_solver::{
    AskSolver, AskSolverForOverflow, CheckProjectionsOfImpl, MatchImplHeader, ReadImplSubject,
    SkipObligationBinder,
};
use cargo_cgp_rustc_spine::RecognizeNilByDefId;
use cargo_cgp_rustc_walk::{
    CompareParts, CountParts, EraseRegions, FindErrorType, FindPlaceholder, HashNode,
    HashObligation, NodeKey, ReadAdtHead, ReadFieldSupertrait, ReadHolderKind,
    RecognizeCheckTraits, RecognizeHasField, TrimUnknownTail,
};
use cargo_cgp_rustc_wired_types::RecognizeContextAdt;
use cargo_cgp_rustc_wiring_entries::RecognizeDelegateComponent;
use cargo_cgp_walk::{
    ContextRecognizerComponent, DepthCapGetterComponent, FieldAccessRecognizerComponent,
    FieldHolderRecognizerComponent, FieldReadFinderComponent, FingerprintTypeProviderComponent,
    HasNodeKeyType, HasSubResultType, ImplSubjectRecognizerComponent, LifetimeEraserComponent,
    MisdirectedImplReaderComponent, NodeKeeper, NodeKeeperComponent, NodeKeyBuilderComponent,
    NodeKeyTypeProviderComponent, ObligationComparerComponent, ObligationFingerprinterComponent,
    ObligationLabelerComponent, ObligationMeasurerComponent, OpenLookupTrimmerComponent,
    OpenTypeRecognizerComponent, OverflowCheckerComponent, ProjectionMismatchFinderComponent,
    ProviderCheckRecognizerComponent, TraitRendererComponent, TypeErrorRecognizerComponent,
    TypeHeadReaderComponent, UseMaxDepth,
};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_middle::ty::{self, Ty, TyCtxt};

/// The compiler handle, as the context of a walk.
#[derive(Clone, Copy, HasField)]
pub struct WalkCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> WalkCx<'tcx> {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types: RustcFactTypes<'tcx>,
        @cargo_cgp.wording: SharedWordings,
        FingerprintTypeProviderComponent: UseType<Fingerprint>,
        NodeKeyTypeProviderComponent: UseType<NodeKey>,
        LeafTypeProviderComponent: UseType<Leaf>,
        BoundPartsReaderComponent: ReadBoundParts,
        ComponentKeyReaderComponent: ReadProviderBlanket,
        ContextRecognizerComponent: RecognizeContextAdt,
        DataDeriveNamerComponent: LookUpDerive,
        DataTraitRecognizerComponent: RecognizeByFieldCrates,
        DepthCapGetterComponent: UseMaxDepth,
        DeriveCheckerComponent: ReadDeclaredKind,
        DispatchStepReaderComponent: ReadFirstVariant,
        DispatchWalkReaderComponent: ReadWalkName,
        FailedCheckExplainerComponent: NameRequirement,
        FieldAccessRecognizerComponent: RecognizeHasField,
        FieldReadFinderComponent: ReadFieldSupertrait,
        FieldHolderRecognizerComponent: ReadHolderKind,
        HoldsCheckerComponent: AskSolver,
        ImplObligationReaderComponent: MatchImplHeader,
        ImplSubjectRecognizerComponent: ReadImplSubject,
        LeafCaseClassifierComponent: NameRequirement,
        LifetimeEraserComponent: EraseRegions,
        MisdirectedImplReaderComponent: ReadMisdirectedClauses,
        NamespaceRecognizerComponent: RecognizeNamespaceByImpls,
        NilRecognizerComponent: RecognizeNilByDefId,
        NodeKeeperComponent: KeepNothing,
        NodeKeyBuilderComponent: HashNode,
        ObligationBuilderComponent: BindBound,
        ObligationFingerprinterComponent: HashObligation,
        ObligationLabelerComponent: LabelByTrait,
        OpenLookupTrimmerComponent: TrimUnknownTail,
        OpenTypeRecognizerComponent: FindPlaceholder,
        OwnCauseFinderComponent: NameRequirement,
        PartialReaderComponent: ReadPresenceMarkers,
        ProjectionMismatchFinderComponent: CheckProjectionsOfImpl,
        ProviderCheckRecognizerComponent: RecognizeCheckTraits,
        ProviderContextReaderComponent: ReadContextArgument,
        ProviderTraitFinderComponent: ReadConsumerBlanket,
        RedirectRecognizerComponent: RecognizeRedirectLookup,
        TableLookupRecognizerComponent: RecognizeDelegateComponent,
        TraitRefReaderComponent: SkipObligationBinder,
        TraitRendererComponent: RenderTraitGenerics,
        TyPrinterComponent: PrintErasedTy,
        TypeErrorRecognizerComponent: FindErrorType,
        TypeHeadReaderComponent: ReadAdtHead,
        ObligationMeasurerComponent: CountParts,
        ObligationComparerComponent: CompareParts,
        OverflowCheckerComponent: AskSolverForOverflow,
    }
}

/// Names a requirement that no impl meets by its own words, and no other cause.
pub struct NameRequirement;

#[cgp_impl(NameRequirement)]
#[use_type(
    HasLeafType.{Leaf = Leaf},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl<'tcx> LeafCaseClassifier {
    fn classify_leaf_case(
        &self,
        bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
        _mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let summary = bound.to_string();
        Some(Claim::Take(Leaf::Bound(Bound { summary, fix: None })))
    }
}

#[cgp_impl(NameRequirement)]
#[use_type(HasLeafType.Leaf, HasTraitRefType.TraitRef, HasObligationType.Obligation)]
impl OwnCauseFinder {
    fn own_cause(
        &self,
        _bound: TraitRef,
        _parent: Option<TraitRef>,
        _failing: &[Obligation],
    ) -> Option<Leaf> {
        None
    }
}

#[cgp_impl(NameRequirement)]
#[use_type(HasLeafType.Leaf, HasTyType.Ty, HasObligationType.Obligation)]
impl FailedCheckExplainer {
    fn failed_check_cause(&self, _failing: &[Obligation], _context: Ty) -> Option<Leaf> {
        None
    }
}

/// Keeps no result, so each walk starts anew.
#[cgp_impl(new KeepNothing)]
#[use_type(HasNodeKeyType.NodeKey, HasSubResultType.SubResult)]
impl NodeKeeper {
    fn kept_node(&self, _key: &NodeKey) -> Option<SubResult> {
        None
    }

    fn keep_node(&self, _key: NodeKey, _result: SubResult) {}
}
