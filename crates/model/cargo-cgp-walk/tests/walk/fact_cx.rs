//! A fact context that answers from a small program, in place of the compiler.

use cargo_cgp_cause::{
    DepNode, EMPTY_PRODUCT, FieldlessVariantNamer, FieldlessVariantNamerComponent, HasLeafType,
    LeafTypeProviderComponent, Subject,
};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::*;
use cargo_cgp_leaf_case::{
    FailedCheckExplainer, FailedCheckExplainerComponent, LeafCaseClassifier,
    LeafCaseClassifierComponent, OwnCauseFinder, OwnCauseFinderComponent,
};
use cargo_cgp_partial::{
    HasPartialReadType, PartialKind, PartialMembers, PartialRead, PartialReader,
    PartialReaderComponent,
};
use cargo_cgp_walk::*;
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TestTy {
    /// A type, by its name.
    Named(&'static str),
    /// The builder of the struct of the name.
    Builder(&'static str),
    /// A type that holds itself so many times, for a lookup that grows.
    Nested(u32),
    /// A pair of types, by their names.
    Pair(&'static str, &'static str),
    /// The variants that a dispatch walk has not tried: the name of the first, with its payload.
    Variants(&'static str, &'static str),
    /// A type that a call leaves open.
    Open,
    /// A type that another error spoiled.
    Error,
}

use TestTy::{Builder, Error, Named, Nested, Open, Pair, Variants};

/// An obligation of a test's program: a trait, its type, and the trait's arguments. The lifetime
/// is zero when it is erased.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TestBound {
    pub trait_name: &'static str,
    pub ty: TestTy,
    pub args: [Option<TestTy>; 2],
    pub lifetime: u8,
}

/// The obligation that `ty` implements `trait_name` for `args`.
pub fn bound(trait_name: &'static str, ty: TestTy, args: &[TestTy]) -> TestBound {
    TestBound {
        trait_name,
        ty,
        args: [0, 1].map(|at| args.get(at).copied()),
        lifetime: 0,
    }
}

/// The mismatch of the associated type of `bound`, which has to be a `u8`.
pub fn mismatch(bound: TestBound) -> ProjectionMismatch<TestFactCx> {
    ProjectionMismatch::<TestFactCx> {
        trait_ref: bound,
        trait_did: bound.trait_name,
        owner: bound.ty,
        assoc_did: "Assoc",
        alias: Named("Assoc"),
        expected: Named("u8"),
    }
}

/// The bounds of the impl that a program has for an obligation, or `None` without one.
pub type Impls = fn(TestBound) -> Option<Vec<TestBound>>;

/// A program, with the walk's cache.
#[derive(HasField)]
pub struct TestFactCx {
    pub impls: Impls,
    /// The obligations that hold.
    pub holding: Vec<TestBound>,
    /// The requirements whose impl names the form of their type.
    pub for_types: Vec<TestBound>,
    /// The requirements whose impl needs an associated type to be another one, with that type.
    pub mismatches: Vec<(TestBound, TestBound)>,
    /// The provider obligations whose impl names the consumer trait: the bounds of that impl.
    pub misdirected: Vec<(TestBound, Vec<TestBound>)>,
    /// The requirements that are causes themselves, though an impl is there for them.
    pub own_causes: Vec<TestBound>,
    /// The types whose failed checks have a cause.
    pub hand_wired: Vec<TestTy>,
    /// The requirements that are dead-ends of the routing.
    pub dead_ends: Vec<TestBound>,
    /// The requirements for which no case has a cause.
    pub unclaimed: Vec<TestBound>,
    /// The look-ups whose key has an open end, with the one that an entry could answer.
    pub trimmed: Vec<(TestBound, TestBound)>,
    /// The size of each type.
    pub sizes: fn(TestTy) -> usize,
    /// Whether a requirement, the first, is held in another one.
    pub held: fn(TestBound, TestBound) -> bool,
    /// Whether the compiler gives up on a requirement.
    pub overflowing: fn(TestBound) -> bool,
    pub depth_cap: u32,
    pub cache: ResolveCache<TestFactCx>,
}

/// The size of `ty`: one, and for a type that holds itself one more for each time.
pub fn size(ty: TestTy) -> usize {
    match ty {
        Nested(depth) => 1 + depth as usize,
        _ => 1,
    }
}

/// Whether `later` holds `earlier`: each type is the same, or holds itself more often.
pub fn held(earlier: TestBound, later: TestBound) -> bool {
    let types = |bound: TestBound| std::iter::once(Some(bound.ty)).chain(bound.args);
    types(earlier).zip(types(later)).all(|pair| match pair {
        (Some(Nested(earlier)), Some(Nested(later))) => earlier <= later,
        (earlier, later) => earlier == later,
    })
}

/// A program with the impls `impls`, where nothing else is out of the ordinary.
pub fn program(impls: Impls) -> TestFactCx {
    TestFactCx {
        impls,
        holding: Vec::new(),
        for_types: Vec::new(),
        mismatches: Vec::new(),
        misdirected: Vec::new(),
        own_causes: Vec::new(),
        hand_wired: Vec::new(),
        dead_ends: Vec::new(),
        unclaimed: Vec::new(),
        trimmed: Vec::new(),
        sizes: size,
        held,
        overflowing: |_| false,
        depth_cap: 20,
        cache: ResolveCache::default(),
    }
}

impl HasResolveCache for TestFactCx {
    type CacheTypes = Self;

    fn resolve_cache(&self) -> &ResolveCache<Self> {
        &self.cache
    }
}

/// The text of `ty`. The empty list reads as the tool writes it.
pub fn text(ty: TestTy) -> String {
    match ty {
        Named("Nil") => EMPTY_PRODUCT.to_owned(),
        Named(name) => name.to_owned(),
        Builder(name) => format!("builder of {name}"),
        Nested(0) => "Grow".to_owned(),
        Nested(depth) => format!("Grow<{}>", text(Nested(depth - 1))),
        Pair(first, second) => format!("Pair<{first}, {second}>"),
        Variants(name, payload) => format!("{name}({payload}) | .."),
        Open => "_".to_owned(),
        Error => "{type error}".to_owned(),
    }
}

/// The trait of `bound` with its arguments after the first `skip` types.
fn trait_text(bound: TestBound, skip: usize) -> String {
    let types = std::iter::once(bound.ty).chain(bound.args.into_iter().flatten());
    let args: Vec<_> = types.skip(skip).map(text).collect();
    if args.is_empty() {
        bound.trait_name.to_owned()
    } else {
        format!("{}<{}>", bound.trait_name, args.join(", "))
    }
}

/// Whether one of the types of `bound` is `ty`.
fn holds_ty(bound: TestBound, ty: TestTy) -> bool {
    bound.ty == ty || bound.args.contains(&Some(ty))
}

/// Answers each fact from the program, and from the names of its traits: `CanX` is a consumer
/// trait and `Xer` its provider trait, as `CanShow` and `Shower` are.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound}, HasTraitRefType.{TraitRef = TestBound})]
impl TraitRefReader {
    fn trait_ref_of(&self, obligation: Obligation) -> TraitRef {
        obligation
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound}, HasTraitRefType.{TraitRef = TestBound})]
impl ObligationBuilder {
    fn obligation_of(&self, bound: TraitRef) -> Obligation {
        bound
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasTraitRefType.{TraitRef = TestBound},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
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

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTraitRefType.{TraitRef = TestBound}, HasTyType.{Ty = TestTy})]
impl ProviderContextReader {
    fn provider_context(&self, bound: TraitRef) -> Option<Ty> {
        bound.args[0]
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl ComponentKeyReader {
    fn component_key_of(&self, trait_did: DefId) -> Option<Ty> {
        ["Shower", "Greeter"]
            .contains(&trait_did)
            .then_some(Named("Component"))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderTraitFinder {
    fn provider_trait_of(&self, trait_did: DefId) -> Option<DefId> {
        match trait_did {
            "CanShow" => Some("Shower"),
            "CanGreet" => Some("Greeter"),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl ImplObligationReader {
    fn impl_obligations(
        &self,
        #[implicit] impls: &Impls,
        obligation: Obligation,
    ) -> Option<Vec<Obligation>> {
        impls(obligation)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl HoldsChecker {
    fn holds(&self, #[implicit] holding: &Vec<TestBound>, obligation: Obligation) -> bool {
        holding.contains(&obligation)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl DataTraitRecognizer {
    fn is_data_trait(&self, trait_did: DefId) -> bool {
        ["HasBuilder", "HasExtractor", "CanUpcast", "HasField"].contains(&trait_did)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl DataDeriveNamer {
    fn data_derive(&self, trait_did: DefId) -> Option<&'static str> {
        match trait_did {
            "HasBuilder" => Some("BuildField"),
            "HasExtractor" => Some("ExtractField"),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy})]
impl DeriveChecker {
    fn derive_applies(&self, ty: Ty, derive: &str) -> bool {
        // `Kind` is the one enum.
        (ty == Named("Kind")) == (derive == "ExtractField")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl DispatchWalkReader {
    fn dispatch_walk_method(&self, trait_did: DefId) -> Option<String> {
        (trait_did == "AreaWalk").then(|| "area".to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy})]
impl DispatchStepReader {
    fn dispatch_step_payload(&self, ty: Ty) -> Option<(String, Ty)> {
        match ty {
            Variants(name, payload) => Some((name.to_owned(), Named(payload))),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy})]
impl NilRecognizer {
    fn is_nil(&self, ty: Ty) -> bool {
        ty == Named("Nil")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy})]
impl RedirectRecognizer {
    fn is_redirect(&self, ty: Ty) -> bool {
        ty == Named("RedirectLookup")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        text(ty)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTraitRefType.{TraitRef = TestBound})]
impl TraitRenderer {
    fn render_trait(&self, bound: TraitRef, skip: usize) -> String {
        trait_text(bound, skip)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy}, HasPartialReadType.{open PartialRead})]
impl PartialReader {
    fn read_partial(&self, ty: Ty) -> Option<PartialRead> {
        let Builder(target) = ty else {
            return None;
        };
        Some(PartialRead {
            kind: PartialKind::Builder,
            target: Named(target),
            members: PartialMembers(Vec::new()),
        })
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TableLookupRecognizer {
    fn is_table_lookup(&self, trait_did: DefId) -> bool {
        trait_did == "DelegateComponent"
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderCheckRecognizer {
    fn is_provider_check(&self, trait_did: DefId) -> bool {
        ["CanUseComponent", "IsProviderFor"].contains(&trait_did)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl FieldAccessRecognizer {
    fn is_field_access(&self, trait_did: DefId) -> bool {
        trait_did == "HasField"
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl FieldReadFinder {
    fn field_read(&self, change: Obligation) -> Option<Obligation> {
        (change.trait_name == "HasFieldMut").then_some(TestBound {
            trait_name: "HasField",
            ..change
        })
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl NamespaceRecognizer {
    fn is_namespace(&self, trait_did: DefId) -> bool {
        trait_did == "ShopNamespace"
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy})]
impl FieldHolderRecognizer {
    fn can_have_fields(&self, ty: Ty) -> bool {
        // `Kind` is the one enum.
        ![Named("Kind"), Named("u8")].contains(&ty)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl ImplSubjectRecognizer {
    fn is_met_by_impl_for_type(
        &self,
        #[implicit] for_types: &Vec<TestBound>,
        obligation: Obligation,
    ) -> bool {
        for_types.contains(&obligation)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl LifetimeEraser {
    fn erase_lifetimes(&self, obligation: Obligation) -> Obligation {
        TestBound {
            lifetime: 0,
            ..obligation
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasObligationType.{Obligation = TestBound},
    HasFingerprintType.{Fingerprint = TestBound},
)]
impl ObligationFingerprinter {
    fn fingerprint(&self, obligation: Obligation) -> Fingerprint {
        obligation
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasObligationType.{Obligation = TestBound},
    HasTyType.{Ty = TestTy},
    HasNodeKeyType.{NodeKey = (TestBound, TestTy)},
)]
impl NodeKeyBuilder {
    fn node_key(&self, obligation: Obligation, context: Ty) -> NodeKey {
        (obligation, context)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl OpenTypeRecognizer {
    fn holds_open_type(&self, obligation: Obligation) -> bool {
        holds_ty(obligation, Open)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl TypeErrorRecognizer {
    fn holds_type_error(&self, obligation: Obligation) -> bool {
        holds_ty(obligation, Error)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ContextRecognizer {
    fn can_be_context(&self, ty: Ty) -> bool {
        [Named("App"), Named("Inner")].contains(&ty)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound}, HasTyType.{Ty = TestTy})]
impl ObligationLabeler {
    fn label_obligation(&self, obligation: Obligation, context: Ty) -> Option<DepNode> {
        let is_routing = obligation.trait_name == "Shower" && obligation.ty == context;
        if is_routing || ["DelegateComponent", "AreaWalk"].contains(&obligation.trait_name) {
            return None;
        }
        Some(DepNode::Trait {
            trait_ref: trait_text(obligation, 1),
            subject: Subject::Type(text(obligation.ty)),
        })
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl OpenLookupTrimmer {
    fn trim_open_lookup(
        &self,
        #[implicit] trimmed: &Vec<(TestBound, TestBound)>,
        lookup: Obligation,
    ) -> Obligation {
        let mut trimmed = trimmed.iter();
        let found = trimmed.find(|(open, _)| *open == lookup);
        found.map_or(lookup, |&(_, trimmed)| trimmed)
    }
}

/// The mismatch that `mismatches` has for `obligation`.
fn find_mismatch(
    mismatches: &[(TestBound, TestBound)],
    obligation: TestBound,
) -> Option<ProjectionMismatch<TestFactCx>> {
    let mut mismatches = mismatches.iter();
    let found = mismatches.find(|(node, _)| *node == obligation);
    found.map(|&(_, bound)| mismatch(bound))
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasObligationType.{Obligation = TestBound},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl ProjectionMismatchFinder {
    fn projection_mismatch(
        &self,
        #[implicit] mismatches: &Vec<(TestBound, TestBound)>,
        obligation: Obligation,
    ) -> Option<ProjectionMismatch> {
        find_mismatch(mismatches, obligation)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasObligationType.{Obligation = TestBound},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl MisdirectedImplReader {
    fn misdirected_obligations(
        &self,
        #[implicit] misdirected: &Vec<(TestBound, Vec<TestBound>)>,
        obligation: Obligation,
    ) -> Option<Vec<Obligation>> {
        let mut misdirected = misdirected.iter();
        let found = misdirected.find(|(node, _)| *node == obligation);
        found.map(|(_, bounds)| bounds.clone())
    }

    fn misdirected_mismatch(
        &self,
        #[implicit] mismatches: &Vec<(TestBound, TestBound)>,
        obligation: Obligation,
    ) -> Option<ProjectionMismatch> {
        find_mismatch(mismatches, obligation)
    }
}

/// The cause that `bound` is, as text.
pub fn unmet(bound: TestBound) -> String {
    format!("{} of {}", trait_text(bound, 1), text(bound.ty))
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasLeafType.{Leaf = String},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl LeafCaseClassifier {
    fn classify_leaf_case(
        &self,
        #[implicit] dead_ends: &Vec<TestBound>,
        #[implicit] unclaimed: &Vec<TestBound>,
        bound: TraitRef,
        _context: Ty,
        _parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        if dead_ends.contains(&bound) {
            return Some(Claim::Drop);
        }
        if unclaimed.contains(&bound) {
            return None;
        }
        let cause = unmet(bound);
        Some(Claim::Take(match mismatch {
            Some(mismatch) => format!("{cause} is no {}", text(mismatch.expected)),
            None => cause,
        }))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasLeafType.{Leaf = String},
    HasTraitRefType.{TraitRef = TestBound},
    HasObligationType.{Obligation = TestBound},
)]
impl OwnCauseFinder {
    fn own_cause(
        &self,
        #[implicit] own_causes: &Vec<TestBound>,
        bound: TraitRef,
        parent: Option<TraitRef>,
        failing: &[Obligation],
    ) -> Option<Leaf> {
        (own_causes.contains(&bound) && !failing.is_empty()).then(|| match parent {
            Some(parent) => format!("{} for {}", unmet(bound), unmet(parent)),
            None => format!("{} itself", unmet(bound)),
        })
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasLeafType.{Leaf = String},
    HasTyType.{Ty = TestTy},
    HasObligationType.{Obligation = TestBound},
)]
impl FailedCheckExplainer {
    fn failed_check_cause(
        &self,
        #[implicit] hand_wired: &Vec<TestTy>,
        failing: &[Obligation],
        context: Ty,
    ) -> Option<Leaf> {
        (hand_wired.contains(&context) && !failing.is_empty())
            .then(|| format!("{} is wired by hand", text(context)))
    }
}

#[cgp_impl(AnswerFromProgram)]
impl FieldlessVariantNamer<String> {
    fn name_fieldless_variant(&self, cause: &mut String, variant: &str) {
        cause.push_str(&format!(" for {variant}"));
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = TestTy}, HasDefIdType.{DefId = &'static str})]
impl TypeHeadReader {
    fn type_head(&self, ty: Ty) -> Option<DefId> {
        match ty {
            Named(name) => Some(name),
            Builder(_) => Some("Builder"),
            Nested(_) => Some("Grow"),
            Pair(..) | Variants(..) | Open | Error => None,
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl ObligationMeasurer {
    fn written_size(
        &self,
        #[implicit] sizes: &fn(TestTy) -> usize,
        obligation: Obligation,
    ) -> usize {
        let args = obligation.args.into_iter().flatten();
        std::iter::once(obligation.ty).chain(args).map(sizes).sum()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl ObligationComparer {
    fn is_held_in(
        &self,
        #[implicit] held: &fn(TestBound, TestBound) -> bool,
        earlier: Obligation,
        later: Obligation,
    ) -> bool {
        held(earlier, later)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = TestBound})]
impl OverflowChecker {
    fn overflows(
        &self,
        #[implicit] overflowing: &fn(TestBound) -> bool,
        obligation: Obligation,
    ) -> bool {
        overflowing(obligation)
    }
}

#[cgp_impl(AnswerFromProgram)]
impl DepthCapGetter {
    fn depth_cap(&self, #[implicit] depth_cap: u32) -> u32 {
        depth_cap
    }
}

delegate_components! {
    TestFactCx {
        LeafTypeProviderComponent: UseType<String>,
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<TestTy>,
        TraitRefTypeProviderComponent: UseType<TestBound>,
        ObligationTypeProviderComponent: UseType<TestBound>,
        FingerprintTypeProviderComponent: UseType<TestBound>,
        NodeKeyTypeProviderComponent: UseType<(TestBound, TestTy)>,
        NodeKeeperComponent: KeepInCache,
        [
            TraitRefReaderComponent,
            ObligationBuilderComponent,
            BoundPartsReaderComponent,
            ProviderContextReaderComponent,
            ComponentKeyReaderComponent,
            ProviderTraitFinderComponent,
            ImplObligationReaderComponent,
            HoldsCheckerComponent,
            DataTraitRecognizerComponent,
            DataDeriveNamerComponent,
            DeriveCheckerComponent,
            DispatchWalkReaderComponent,
            DispatchStepReaderComponent,
            NilRecognizerComponent,
            RedirectRecognizerComponent,
            TyPrinterComponent,
            TraitRendererComponent,
            PartialReaderComponent,
            TableLookupRecognizerComponent,
            ProviderCheckRecognizerComponent,
            FieldAccessRecognizerComponent,
            FieldReadFinderComponent,
            FieldHolderRecognizerComponent,
            NamespaceRecognizerComponent,
            ImplSubjectRecognizerComponent,
            LifetimeEraserComponent,
            ObligationFingerprinterComponent,
            NodeKeyBuilderComponent,
            OpenTypeRecognizerComponent,
            TypeErrorRecognizerComponent,
            ContextRecognizerComponent,
            ObligationLabelerComponent,
            OpenLookupTrimmerComponent,
            ProjectionMismatchFinderComponent,
            MisdirectedImplReaderComponent,
            LeafCaseClassifierComponent,
            OwnCauseFinderComponent,
            FailedCheckExplainerComponent,
            FieldlessVariantNamerComponent,
            DepthCapGetterComponent,
            TypeHeadReaderComponent,
            ObligationMeasurerComponent,
            ObligationComparerComponent,
            OverflowCheckerComponent,
        ]: AnswerFromProgram,
    }
}
