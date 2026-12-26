//! A program with provider impls, given as lists, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    ByteRangeReader, ByteRangeReaderComponent, ComponentKeyReader, ComponentKeyReaderComponent,
    ConsumerTraitFinder, ConsumerTraitFinderComponent, DefIdTypeProviderComponent, HasDefIdType,
    HasSpanType, HasTyType, ItemNamer, ItemNamerComponent, ProviderTraitFinder,
    ProviderTraitFinderComponent, ScopeNamer, ScopeNamerComponent, SourceTextReader,
    SourceTextReaderComponent, SpanTypeProviderComponent, TyTypeProviderComponent, TypeNamer,
    TypeNamerComponent,
};
use cargo_cgp_trait_misuse::{
    ArgumentKind, BoundedType, ContextImpl, ContextImplLister, ContextImplListerComponent,
    HasWrittenImplTypes, ImplForType, MissingMarkerRecognizer, MissingMarkerRecognizerComponent,
    SelfType, TypeImplLister, TypeImplListerComponent, TypeParamCounter, TypeParamCounterComponent,
    WrittenArgument, WrittenBound, WrittenTrait,
};
use cgp::prelude::*;

/// A place in the source, with its text when that is at hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct At {
    pub range: ByteRange,
    pub text: Option<&'static str>,
}

/// The place of the bytes from `lo` to `hi`, without a text.
pub fn at(lo: u32, hi: u32) -> At {
    At {
        range: ByteRange { lo, hi },
        text: None,
    }
}

/// A component of the program: its consumer trait, when it has one, its provider trait, and its
/// key.
#[derive(Clone, Copy)]
pub struct Component {
    pub consumer: Option<&'static str>,
    pub provider: &'static str,
    pub key: &'static str,
}

/// What the compiler says of a program. A definition is its path, and a type its text.
#[derive(Clone, HasField)]
pub struct ProgramCx {
    pub context_impls: Vec<ContextImpl<ProgramCx>>,
    /// The impls for a type, each with the place of the type.
    pub type_impls: Vec<(At, ImplForType<ProgramCx>)>,
    pub components: Vec<Component>,
    /// How many type parameters each provider trait has.
    pub type_params: Vec<(&'static str, usize)>,
    /// The provider and the key of each impl of the marker.
    pub markers: Vec<(&'static str, &'static str)>,
    /// The names that the module around an impl has: the impl, the trait, and the name.
    pub module_names: Vec<(&'static str, &'static str, &'static str)>,
}

/// A program without an impl, where `shop::CanGreet` and `shop::Greeter` are the traits of one
/// component, and `shop::CanRead` and `shop::Reader` those of one with a type parameter.
pub fn shop() -> ProgramCx {
    ProgramCx {
        context_impls: Vec::new(),
        type_impls: Vec::new(),
        components: vec![
            Component {
                consumer: Some("shop::CanGreet"),
                provider: "shop::Greeter",
                key: "GreeterComponent",
            },
            Component {
                consumer: Some("shop::CanRead"),
                provider: "shop::Reader",
                key: "ReaderComponent",
            },
        ],
        type_params: vec![("shop::Greeter", 1), ("shop::Reader", 2)],
        markers: Vec::new(),
        module_names: Vec::new(),
    }
}

/// The place of each test impl.
pub const IMPL: At = At {
    range: ByteRange { lo: 100, hi: 200 },
    text: None,
};
/// The call of the macro above the test impls.
pub const CALL: At = At {
    range: ByteRange { lo: 80, hi: 95 },
    text: None,
};

/// The trait `trait_did` with its name at `name`, and with arguments of the kinds `arguments`, each
/// with its text.
pub fn written(
    trait_did: &'static str,
    name: At,
    arguments: &[(ArgumentKind, &'static str)],
) -> WrittenTrait<ProgramCx> {
    let arguments = arguments.iter().map(|&(kind, text)| {
        let span = At {
            text: Some(text),
            ..name
        };
        WrittenArgument::<ProgramCx> { kind, span }
    });
    WrittenTrait::<ProgramCx> {
        trait_did,
        name,
        arguments: arguments.collect(),
    }
}

/// The bound of a type of the kind `bounded` by `bound`.
pub fn bound(bounded: BoundedType, bound: WrittenTrait<ProgramCx>) -> WrittenBound<ProgramCx> {
    WrittenBound::<ProgramCx> { bounded, bound }
}

/// The impl of a test program.
pub const UNIT_IMPL: &str = "impl for shop::Unit";

/// The impl [`UNIT_IMPL`] of `header` for the provider `shop::Unit`, as the program writes it, at
/// [`IMPL`] under the macro at [`CALL`].
pub fn provider_impl(
    header: WrittenTrait<ProgramCx>,
    bounds: Vec<WrittenBound<ProgramCx>>,
) -> ContextImpl<ProgramCx> {
    ContextImpl::<ProgramCx> {
        impl_did: UNIT_IMPL,
        span: IMPL,
        context_param: CALL,
        self_type: SelfType::<ProgramCx>::Provider("shop::Unit"),
        header: Some(header),
        is_header_written: true,
        bounds,
    }
}

/// Answers each fact from the lists.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasWrittenImplTypes.{open ContextImpl})]
impl ContextImplLister {
    fn context_impls(&self, #[implicit] context_impls: &Vec<ContextImpl>) -> Vec<ContextImpl> {
        context_impls.clone()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = At}, HasWrittenImplTypes.{open ImplForType})]
impl TypeImplLister {
    fn impls_for_type_at(
        &self,
        #[implicit] type_impls: &Vec<(At, ImplForType)>,
        span: Span,
    ) -> Vec<ImplForType> {
        let at_place = type_impls.iter().filter(|(place, _)| *place == span);
        at_place.map(|(_, found)| found.clone()).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TypeParamCounter {
    fn type_param_count(
        &self,
        #[implicit] type_params: &Vec<(&'static str, usize)>,
        trait_did: DefId,
    ) -> usize {
        let mut counts = type_params.iter().filter(|(name, _)| *name == trait_did);
        counts.next().map_or(0, |(_, count)| *count)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl MissingMarkerRecognizer {
    fn lacks_marker(
        &self,
        #[implicit] markers: &Vec<(&'static str, &'static str)>,
        provider: DefId,
        key: Ty,
    ) -> bool {
        !markers.contains(&(provider, key))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderTraitFinder {
    fn provider_trait_of(
        &self,
        #[implicit] components: &Vec<Component>,
        trait_did: DefId,
    ) -> Option<DefId> {
        let mut found = components.iter();
        let component = found.find(|component| component.consumer == Some(trait_did))?;
        Some(component.provider)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ConsumerTraitFinder {
    fn consumer_trait_of(
        &self,
        #[implicit] components: &Vec<Component>,
        provider_did: DefId,
        skip: Option<DefId>,
    ) -> Option<DefId> {
        let mut found = components.iter();
        let component = found.find(|component| component.provider == provider_did)?;
        component
            .consumer
            .filter(|&consumer| Some(consumer) != skip)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ComponentKeyReader {
    fn component_key_of(
        &self,
        #[implicit] components: &Vec<Component>,
        trait_did: DefId,
    ) -> Option<Ty> {
        let mut found = components.iter();
        let component = found.find(|component| component.provider == trait_did)?;
        Some(component.key)
    }
}

/// A type in brackets, such as a tuple, has no name.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        (!ty.starts_with('(')).then(|| ty.to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        let (_, name) = item.rsplit_once("::").unwrap_or(("", item));
        name.to_owned()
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
        let (_, _, name) = names.find(|(of, named, _)| *of == owner && *named == item)?;
        Some((*name).to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = At})]
impl SourceTextReader {
    fn source_text(&self, span: Span) -> Option<String> {
        span.text.map(str::to_owned)
    }
}

/// Reads the bytes off the place.
#[cgp_impl(new ReadRangeOfAt)]
#[use_type(HasSpanType.{Span = At})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        span.range
    }
}

delegate_components! {
    ProgramCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<At>,
        ByteRangeReaderComponent: ReadRangeOfAt,
        [
            ContextImplListerComponent,
            TypeImplListerComponent,
            TypeParamCounterComponent,
            MissingMarkerRecognizerComponent,
            ProviderTraitFinderComponent,
            ConsumerTraitFinderComponent,
            ComponentKeyReaderComponent,
            TypeNamerComponent,
            ItemNamerComponent,
            ScopeNamerComponent,
            SourceTextReaderComponent,
        ]: AnswerFromProgram,
    }
}
