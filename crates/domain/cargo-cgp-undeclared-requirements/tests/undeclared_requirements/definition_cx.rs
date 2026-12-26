//! A program with impls, traits, and source text, given as lists, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    AbstractTypeReader, AbstractTypeReaderComponent, ByteRangeReader, ByteRangeReaderComponent,
    ComponentKeyReader, ComponentKeyReaderComponent, ContextParamFinder,
    ContextParamFinderComponent, DefIdTypeProviderComponent, DefinitionLocator,
    DefinitionLocatorComponent, HasDefIdType, HasImplHeaderType, HasObligationType, HasSpanType,
    HasTyType, HoldsUnderChecker, HoldsUnderCheckerComponent, ImplHeader, ImplHeaderReader,
    ImplHeaderReaderComponent, ItemNamer, ItemNamerComponent, ObligationTypeProviderComponent,
    OwnNameTyPrinter, OwnNameTyPrinterComponent, ParamRecognizer, ParamRecognizerComponent,
    ProviderTraitFinder, ProviderTraitFinderComponent, ScopeNamer, ScopeNamerComponent,
    SourceTextReader, SourceTextReaderComponent, SpanTypeProviderComponent, TraitParam,
    TraitParamLister, TraitParamListerComponent, TyTypeProviderComponent,
};
use cargo_cgp_undeclared_requirements::{
    AssociatedItemLister, AssociatedItemListerComponent, BlanketImplLister,
    BlanketImplListerComponent, ContextBoundPrinter, ContextBoundPrinterComponent,
    ContextParamImpl, ContextParamImplLister, ContextParamImplListerComponent, HasDefinitionTypes,
    MethodOwner, MethodOwnerLister, MethodOwnerListerComponent, PrecedingTextReader,
    PrecedingTextReaderComponent, TraitRequirement, TraitRequirementLister,
    TraitRequirementListerComponent, TraitSearcher, TraitSearcherComponent,
};
use cgp::prelude::*;

/// What a trait of the program is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The consumer trait of a component.
    Consumer,
    /// The consumer trait of an abstract type.
    AbstractType,
    /// A provider trait.
    Provider,
    /// Any other trait.
    Plain,
}

/// A trait of the program.
#[derive(Debug, Clone)]
pub struct Trait {
    pub path: &'static str,
    pub kind: Kind,
    pub params: Vec<TraitParam>,
    /// Its items, each with its place and whether it is a type.
    pub items: Vec<(&'static str, ByteRange, bool)>,
}

/// A requirement: the trait with its arguments, and the type that it is on.
pub type Bound = (&'static str, &'static str);

/// What the compiler says of a program. A definition is its path, and a type its text, in which
/// each generic parameter begins with a `?`.
#[derive(Clone, HasField)]
pub struct ProgramCx {
    pub context_impls: Vec<ContextParamImpl<ProgramCx>>,
    pub headers: Vec<(&'static str, ImplHeader<ProgramCx>)>,
    /// What the trait of each impl requires.
    pub required: Vec<(&'static str, TraitRequirement<ProgramCx>)>,
    /// What holds under the declarations of each impl.
    pub declared: Vec<(&'static str, Bound)>,
    /// The methods, each with its place and what it belongs to.
    pub methods: Vec<(ByteRange, MethodOwner<ProgramCx>)>,
    /// The impls for a type parameter: the trait, and the impl.
    pub blanket: Vec<(&'static str, &'static str)>,
    pub traits: Vec<Trait>,
    /// The names that the module around a definition has: the definition, the trait, and the name.
    pub module_names: Vec<(&'static str, &'static str, &'static str)>,
    /// The text of the program, or `None` when it is not at hand.
    pub source: Option<&'static str>,
}

/// A change to a program, for a test that takes one sign away.
pub type Change = fn(&mut ProgramCx);

/// The bytes from `lo` to `hi`.
pub fn at(lo: u32, hi: u32) -> ByteRange {
    ByteRange { lo, hi }
}

/// The impl of the provider `GreetHello` for `Greeter`, over the context `?Context`, whose method
/// has the bytes 140 to 180 and its body those from 150.
pub const PROVIDER_IMPL: &str = "impl Greeter for GreetHello";
/// Where the macro of that impl was called.
pub const CALL: ByteRange = ByteRange { lo: 80, hi: 95 };
/// A place in the method of that impl.
pub const IN_METHOD: ByteRange = ByteRange { lo: 160, hi: 165 };

/// The impl `impl_did` at the bytes from `lo` to `lo + 100`, written by the macro called at `call`,
/// with a method whose body is the second half.
pub fn context_impl(
    impl_did: &'static str,
    lo: u32,
    call: ByteRange,
) -> ContextParamImpl<ProgramCx> {
    ContextParamImpl::<ProgramCx> {
        impl_did,
        range: at(lo, lo + 100),
        context_param: call,
        method_bodies: vec![at(lo + 50, lo + 80)],
    }
}

/// A header of `trait_did` for `self_type` over `first_argument`.
pub fn header(
    trait_did: &'static str,
    self_type: &'static str,
    first_argument: Option<&'static str>,
) -> ImplHeader<ProgramCx> {
    ImplHeader::<ProgramCx> {
        trait_did,
        self_type,
        first_argument,
    }
}

/// The requirement `bound`, by the trait `trait_did`, on `bounded`.
pub fn requires(
    trait_did: &'static str,
    bound: &'static str,
    bounded: &'static str,
) -> TraitRequirement<ProgramCx> {
    TraitRequirement::<ProgramCx> {
        obligation: (bound, bounded),
        trait_did,
        bounded,
    }
}

/// The trait `path` with the types `types`, whose places begin at `lo`.
pub fn declares(path: &'static str, kind: Kind, lo: u32, types: &[&'static str]) -> Trait {
    let places = (lo..).step_by(10);
    Trait {
        path,
        kind,
        params: Vec::new(),
        items: std::iter::zip(types, places)
            .map(|(name, lo)| (*name, at(lo, lo + 10), true))
            .collect(),
    }
}

/// A program with the provider [`PROVIDER_IMPL`], whose component requires `HasName` and the
/// abstract type `Error` of the context, and which declares neither.
pub fn shop() -> ProgramCx {
    ProgramCx {
        context_impls: vec![context_impl(PROVIDER_IMPL, 100, CALL)],
        headers: vec![(
            PROVIDER_IMPL,
            header("shop::Greeter", "GreetHello", Some("?Context")),
        )],
        required: vec![
            (
                PROVIDER_IMPL,
                requires("shop::HasName", "HasName", "?Context"),
            ),
            (
                PROVIDER_IMPL,
                requires("cgp::HasErrorType", "HasErrorType", "?Context"),
            ),
        ],
        declared: Vec::new(),
        methods: vec![(at(140, 180), MethodOwner::<ProgramCx>::Impl(PROVIDER_IMPL))],
        blanket: Vec::new(),
        traits: vec![
            declares("shop::Greeter", Kind::Provider, 10, &[]),
            declares("shop::CanGreet", Kind::Consumer, 20, &[]),
            declares("shop::HasName", Kind::Plain, 30, &[]),
            declares("cgp::HasErrorType", Kind::AbstractType, 40, &["Error"]),
        ],
        module_names: Vec::new(),
        source: None,
    }
}

impl ProgramCx {
    /// The trait `path`.
    pub fn trait_at(&mut self, path: &str) -> &mut Trait {
        let mut found = self.traits.iter_mut();
        found
            .find(|declared| declared.path == path)
            .expect("the trait is declared")
    }

    /// The impl [`PROVIDER_IMPL`].
    pub fn provider(&mut self) -> &mut ContextParamImpl<ProgramCx> {
        &mut self.context_impls[0]
    }
}

/// The last segment of `path`.
fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// The kind of the trait `path`, or `Plain` for an unknown one.
fn kind_of(traits: &[Trait], path: &str) -> Kind {
    let mut found = traits.iter();
    found
        .find(|declared| declared.path == path)
        .map_or(Kind::Plain, |declared| declared.kind)
}

/// Answers each fact from the lists.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefinitionTypes.{open ContextParamImpl})]
impl ContextParamImplLister {
    fn context_param_impls(
        &self,
        #[implicit] context_impls: &Vec<ContextParamImpl>,
    ) -> Vec<ContextParamImpl> {
        context_impls.clone()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasImplHeaderType.{open ImplHeader})]
impl ImplHeaderReader {
    fn impl_header(
        &self,
        #[implicit] headers: &Vec<(&'static str, ImplHeader)>,
        impl_did: DefId,
    ) -> ImplHeader {
        let mut found = headers.iter().filter(|(of, _)| *of == impl_did);
        found.next().expect("the impl is of a trait").1
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasDefinitionTypes.{open TraitRequirement})]
impl TraitRequirementLister {
    fn trait_requirements(
        &self,
        #[implicit] required: &Vec<(&'static str, TraitRequirement)>,
        impl_did: DefId,
    ) -> Vec<TraitRequirement> {
        let of_impl = required.iter().filter(|(of, _)| *of == impl_did);
        of_impl.map(|(_, requirement)| *requirement).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasObligationType.{Obligation = Bound})]
impl HoldsUnderChecker {
    fn holds_under(
        &self,
        #[implicit] declared: &Vec<(&'static str, Bound)>,
        obligation: Obligation,
        definition: DefId,
    ) -> bool {
        declared.contains(&(definition, obligation))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasObligationType.{Obligation = Bound}, HasTyType.{Ty = &'static str})]
impl ContextBoundPrinter {
    fn print_context_bound(
        &self,
        obligation: Obligation,
        context: Ty,
        name: Option<&str>,
    ) -> String {
        let bound = obligation.0.replace(context, "Self");
        let arguments = bound.find('<').map_or("", |start| &bound[start..]);
        name.map_or(bound.clone(), |name| format!("{name}{arguments}"))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = ByteRange}, HasDefinitionTypes.{open MethodOwner})]
impl MethodOwnerLister {
    fn method_owners_at(
        &self,
        #[implicit] methods: &Vec<(ByteRange, MethodOwner)>,
        caret: Span,
    ) -> Vec<MethodOwner> {
        let around = methods.iter().filter(|(place, _)| place.contains(caret));
        around.map(|(_, owner)| *owner).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl BlanketImplLister {
    fn blanket_impls(
        &self,
        #[implicit] blanket: &Vec<(&'static str, &'static str)>,
        trait_did: DefId,
    ) -> Vec<DefId> {
        let of_trait = blanket.iter().filter(|(of, _)| *of == trait_did);
        of_trait.map(|(_, impl_did)| *impl_did).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasSpanType.{Span = ByteRange})]
impl ContextParamFinder {
    fn context_param_span(
        &self,
        #[implicit] context_impls: &Vec<ContextParamImpl<ProgramCx>>,
        impl_did: DefId,
    ) -> Option<Span> {
        let mut found = context_impls.iter();
        let found = found.find(|declared| declared.impl_did == impl_did)?;
        Some(found.context_param)
    }
}

/// An item goes by its name.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl AssociatedItemLister {
    fn associated_items(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> Vec<DefId> {
        let of_trait = traits.iter().filter(|declared| declared.path == trait_did);
        let items = of_trait.flat_map(|declared| &declared.items);
        items.map(|(item, _, _)| *item).collect()
    }

    fn associated_types(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> Vec<String> {
        let of_trait = traits.iter().filter(|declared| declared.path == trait_did);
        let items = of_trait.flat_map(|declared| &declared.items);
        let types = items.filter(|(_, _, is_type)| *is_type);
        types
            .map(|(item, _, _)| last_segment(item).to_owned())
            .collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TraitSearcher {
    fn traits_named(&self, #[implicit] traits: &Vec<Trait>, name: &str) -> Vec<DefId> {
        let paths = traits.iter().map(|declared| declared.path);
        paths.filter(|path| last_segment(path) == name).collect()
    }

    fn traits_with_type(&self, #[implicit] traits: &Vec<Trait>, name: &str) -> Vec<DefId> {
        let declares = |declared: &&Trait| {
            let mut items = declared.items.iter();
            items.any(|(item, _, is_type)| *is_type && last_segment(item) == name)
        };
        let found = traits.iter().filter(declares);
        found.map(|declared| declared.path).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasSpanType.{Span = ByteRange})]
impl DefinitionLocator {
    fn definition_span(&self, #[implicit] traits: &Vec<Trait>, item: DefId) -> Span {
        let mut items = traits.iter().flat_map(|declared| &declared.items);
        let found = items.find(|(name, _, _)| *name == item);
        found.expect("the item is declared").1
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = ByteRange})]
impl PrecedingTextReader {
    fn text_before(&self, #[implicit] source: Option<&str>, span: Span) -> Option<String> {
        Some(source?[..span.lo as usize].to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = ByteRange})]
impl SourceTextReader {
    fn source_text(&self, #[implicit] source: Option<&str>, span: Span) -> Option<String> {
        Some(source?[span.lo as usize..span.hi as usize].to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ComponentKeyReader {
    fn component_key_of(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> Option<Ty> {
        (kind_of(traits, trait_did) == Kind::Provider).then_some("Key")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderTraitFinder {
    fn provider_trait_of(
        &self,
        #[implicit] traits: &Vec<Trait>,
        trait_did: DefId,
    ) -> Option<DefId> {
        matches!(
            kind_of(traits, trait_did),
            Kind::Consumer | Kind::AbstractType
        )
        .then_some("the provider trait")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl AbstractTypeReader {
    fn abstract_type_key(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> Option<Ty> {
        (kind_of(traits, trait_did) == Kind::AbstractType).then_some("Key")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TraitParamLister {
    fn trait_params(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> Vec<TraitParam> {
        let mut found = traits.iter().filter(|declared| declared.path == trait_did);
        found
            .next()
            .map_or(Vec::new(), |declared| declared.params.clone())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl ParamRecognizer {
    fn is_type_param(&self, ty: Ty) -> bool {
        ty.starts_with('?')
    }

    fn holds_param(&self, ty: Ty) -> bool {
        ty.contains('?')
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        last_segment(item).to_owned()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl OwnNameTyPrinter {
    fn print_ty_by_own_name(&self, ty: Ty) -> String {
        ty.replace('?', "")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ScopeNamer {
    fn name_in_scope(
        &self,
        #[implicit] module_names: &Vec<(&'static str, &'static str, &'static str)>,
        item: DefId,
        owner: DefId,
    ) -> Option<String> {
        let mut names = module_names.iter();
        let found = names.find(|(of, named, _)| (*of, *named) == (owner, item))?;
        Some(found.2.to_owned())
    }
}

/// Gives the place back, which is its bytes.
#[cgp_impl(new ReadRange)]
#[use_type(HasSpanType.{Span = ByteRange})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        span
    }
}

delegate_components! {
    ProgramCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<ByteRange>,
        ObligationTypeProviderComponent: UseType<Bound>,
        ByteRangeReaderComponent: ReadRange,
        [
            ContextParamImplListerComponent,
            ImplHeaderReaderComponent,
            TraitRequirementListerComponent,
            HoldsUnderCheckerComponent,
            ContextBoundPrinterComponent,
            MethodOwnerListerComponent,
            BlanketImplListerComponent,
            ContextParamFinderComponent,
            AssociatedItemListerComponent,
            TraitSearcherComponent,
            DefinitionLocatorComponent,
            PrecedingTextReaderComponent,
            SourceTextReaderComponent,
            ComponentKeyReaderComponent,
            ProviderTraitFinderComponent,
            AbstractTypeReaderComponent,
            TraitParamListerComponent,
            ParamRecognizerComponent,
            ItemNamerComponent,
            ScopeNamerComponent,
            OwnNameTyPrinterComponent,
        ]: AnswerFromProgram,
    }
}
