//! A program with calls, impls, and traits, given as lists, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    BodyCall, BodyCallLister, BodyCallListerComponent, BoundedTypeLister,
    BoundedTypeListerComponent, ByteRangeReader, ByteRangeReaderComponent, CallTrait,
    CallTraitFinder, CallTraitFinderComponent, CallTypeProviderComponent, ComponentKeyReader,
    ComponentKeyReaderComponent, DefIdTypeProviderComponent, DefinitionLocator,
    DefinitionLocatorComponent, HasBodyCallTypes, HasCallType, HasDefIdType, HasImplHeaderType,
    HasSpanType, HasTyType, ImplHeader, ImplHeaderReader, ImplHeaderReaderComponent, ItemNamer,
    ItemNamerComponent, MacroImplRecognizer, MacroImplRecognizerComponent,
    MisusedDependencyRecognizer, MisusedDependencyRecognizerComponent, NameScopeChecker,
    NameScopeCheckerComponent, OwnNameTyPrinter, OwnNameTyPrinterComponent, ParamRecognizer,
    ParamRecognizerComponent, ProviderTraitFinder, ProviderTraitFinderComponent, ScopeNamer,
    ScopeNamerComponent, SpanTypeProviderComponent, TraitParam, TraitParamLister,
    TraitParamListerComponent, TyTypeProviderComponent, TypeParamNamer, TypeParamNamerComponent,
    WrittenType,
};
use cargo_cgp_undeclared_traits::{
    BlanketTraitRecognizer, BlanketTraitRecognizerComponent, CallScopeReader,
    CallScopeReaderComponent, FixedArgumentReader, FixedArgumentReaderComponent, HasReceiverType,
    HasTraitFunctionType, HeaderArgumentReader, HeaderArgumentReaderComponent, HeldTypeRecognizer,
    HeldTypeRecognizerComponent, ImplParamFinder, ImplParamFinderComponent, ReceiverType,
    ReceiverTypeReader, ReceiverTypeReaderComponent, TraitBoundPrinter, TraitBoundPrinterComponent,
    TraitFunction, TraitFunctionLister, TraitFunctionListerComponent,
};
use cgp::prelude::*;

/// What a trait of the program is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The consumer trait of the component with this provider trait.
    Consumer(&'static str),
    /// A provider trait.
    Provider,
    /// A blanket trait.
    Blanket,
    /// A trait outside CGP.
    Plain,
}

/// A trait of the program.
#[derive(Debug, Clone)]
pub struct Trait {
    pub path: &'static str,
    pub kind: Kind,
    /// Where it is declared.
    pub at: ByteRange,
    pub params: Vec<TraitParam>,
    /// Its functions, each with whether it has a receiver.
    pub functions: Vec<(&'static str, bool)>,
}

/// What a call fixes of its trait, for the question that a decision has to ask.
#[derive(Debug, Clone)]
pub struct Fixed {
    pub call: usize,
    pub function: &'static str,
    pub leading: Vec<&'static str>,
    pub skip_receiver: bool,
    pub arguments: Vec<Option<&'static str>>,
}

/// What the compiler says of a program. A definition is its path, a call its number, and a type its
/// text, in which each generic parameter begins with a `?`.
#[derive(Clone, HasField)]
pub struct ProgramCx {
    /// The calls, each with the place of the function's name.
    pub calls: Vec<(ByteRange, BodyCall<ProgramCx>)>,
    /// The receivers of the method calls. Any other is unread.
    pub receivers: Vec<(usize, ReceiverType<ProgramCx>)>,
    /// The impls that a macro wrote for a definition.
    pub definition_impls: Vec<&'static str>,
    pub headers: Vec<(&'static str, ImplHeader<ProgramCx>)>,
    /// The arguments of the trait of each impl after the first one. An impl without an entry has
    /// none.
    pub header_arguments: Vec<(&'static str, Vec<&'static str>)>,
    /// The bounds of each impl: the trait, and the type that it bounds.
    pub bounds: Vec<(&'static str, &'static str, &'static str)>,
    /// The impls that declare a dependency under this provider trait.
    pub misused: Vec<(&'static str, &'static str)>,
    /// The generic parameters of each impl.
    pub impl_params: Vec<(&'static str, &'static str)>,
    pub traits: Vec<Trait>,
    /// The traits in scope at each call.
    pub in_scope: Vec<(usize, &'static str)>,
    /// The names that the module around an impl has: the impl, the trait, and the name.
    pub module_names: Vec<(&'static str, &'static str, &'static str)>,
    /// The names that a block around an impl has, in the same form.
    pub block_names: Vec<(&'static str, &'static str, &'static str)>,
    pub fixed: Vec<Fixed>,
}

/// A change to a program, for a test that takes one sign away.
pub type Change = fn(&mut ProgramCx);

/// The bytes from `lo` to `hi`.
pub fn at(lo: u32, hi: u32) -> ByteRange {
    ByteRange { lo, hi }
}

/// The caret of the test programs, on a function's name.
pub const CARET: ByteRange = ByteRange { lo: 500, hi: 505 };

/// The impl of a `#[cgp_fn]` for its context `?Self`, over `?T`.
pub const FN_IMPL: &str = "impl Wave";
/// The impl of a `#[cgp_impl]` for the provider `GreetTwice<?Inner>`, over the context `?Context`,
/// and `?T`.
pub const PROVIDER_IMPL: &str = "impl Greeter for GreetTwice";

/// The type parameters `names`.
pub fn types(names: &[&str]) -> Vec<TraitParam> {
    let type_param = |name: &&str| TraitParam {
        name: (*name).to_owned(),
        is_type: true,
    };
    names.iter().map(type_param).collect()
}

/// A trait of the kind `kind`, declared at the bytes from `lo`, with a method `method`.
pub fn declared(path: &'static str, kind: Kind, lo: u32, method: &'static str) -> Trait {
    let params = match kind {
        Kind::Provider => types(&["Context"]),
        _ => Vec::new(),
    };
    Trait {
        path,
        kind,
        at: at(lo, lo + 10),
        params,
        functions: vec![(method, kind != Kind::Provider)],
    }
}

/// The call `call` at the caret of the function `function`, in the impl `impl_did`.
pub fn call_in(
    impl_did: &'static str,
    call: usize,
    function: &str,
    qualifier: Option<WrittenType<ProgramCx>>,
) -> (ByteRange, BodyCall<ProgramCx>) {
    let found = BodyCall::<ProgramCx> {
        call,
        function: function.to_owned(),
        qualifier,
        impl_did: Some(impl_did),
    };
    (CARET, found)
}

/// A program without a call, with the two impls above and the component of `CanGreet`, `Greeter`.
pub fn shop() -> ProgramCx {
    ProgramCx {
        calls: Vec::new(),
        receivers: Vec::new(),
        definition_impls: vec![FN_IMPL, PROVIDER_IMPL],
        headers: vec![
            (
                FN_IMPL,
                ImplHeader::<ProgramCx> {
                    trait_did: "shop::Wave",
                    self_type: "?Self",
                    first_argument: Some("?T"),
                },
            ),
            (
                PROVIDER_IMPL,
                ImplHeader::<ProgramCx> {
                    trait_did: "shop::Greeter",
                    self_type: "GreetTwice<?Inner>",
                    first_argument: Some("?Context"),
                },
            ),
        ],
        header_arguments: Vec::new(),
        bounds: Vec::new(),
        misused: Vec::new(),
        impl_params: vec![
            (FN_IMPL, "wave::T"),
            (PROVIDER_IMPL, "greet::Context"),
            (PROVIDER_IMPL, "greet::Inner"),
            (PROVIDER_IMPL, "greet::T"),
        ],
        traits: vec![
            declared("shop::Greeter", Kind::Provider, 10, "greet"),
            declared(
                "shop::CanGreet",
                Kind::Consumer("shop::Greeter"),
                30,
                "greet",
            ),
        ],
        in_scope: Vec::new(),
        module_names: Vec::new(),
        block_names: Vec::new(),
        fixed: Vec::new(),
    }
}

/// The last segment of `path`.
pub fn last_segment(path: &str) -> String {
    let (_, name) = path.rsplit_once("::").unwrap_or(("", path));
    name.to_owned()
}

/// The type parameter that the definition `param` declares.
fn param_type(param: &'static str) -> &'static str {
    match param {
        "wave::T" | "greet::T" => "?T",
        "greet::Context" => "?Context",
        "greet::Inner" => "?Inner",
        _ => panic!("no parameter is `{param}`"),
    }
}

/// The function `name` of `declared`, when it has one.
fn function_of(declared: &Trait, name: &str) -> Option<TraitFunction<ProgramCx>> {
    let mut functions = declared.functions.iter();
    let (_, has_receiver) = functions.find(|(function, _)| *function == name)?;
    Some(TraitFunction::<ProgramCx> {
        trait_did: declared.path,
        function: declared.path,
        has_receiver: *has_receiver,
    })
}

/// Answers each fact from the lists. A function goes by the path of its trait.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = ByteRange}, HasBodyCallTypes.{open BodyCall})]
impl BodyCallLister {
    fn body_calls_at(
        &self,
        #[implicit] calls: &Vec<(ByteRange, BodyCall)>,
        caret: Span,
    ) -> Vec<BodyCall> {
        let at_caret = calls.iter().filter(|(place, _)| *place == caret);
        at_caret.map(|(_, call)| call.clone()).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasCallType.{Call = usize},
    HasBodyCallTypes.{open WrittenType},
    HasReceiverType.{open ReceiverType},
)]
impl ReceiverTypeReader {
    fn receiver_type(
        &self,
        #[implicit] receivers: &Vec<(usize, ReceiverType)>,
        call: Call,
    ) -> ReceiverType {
        let mut found = receivers.iter().filter(|(of, _)| *of == call);
        found
            .next()
            .map_or(ReceiverType::Unread, |(_, receiver)| *receiver)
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
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl HeaderArgumentReader {
    fn header_arguments(
        &self,
        #[implicit] header_arguments: &Vec<(&'static str, Vec<&'static str>)>,
        impl_did: DefId,
    ) -> Vec<Ty> {
        let mut found = header_arguments.iter().filter(|(of, _)| *of == impl_did);
        found
            .next()
            .map_or_else(Vec::new, |(_, given)| given.clone())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl BoundedTypeLister {
    fn types_bounded_by(
        &self,
        #[implicit] bounds: &Vec<(&'static str, &'static str, &'static str)>,
        impl_did: DefId,
        trait_did: DefId,
    ) -> Vec<Ty> {
        let by_trait = bounds
            .iter()
            .filter(|(of, by, _)| (*of, *by) == (impl_did, trait_did));
        by_trait.map(|(_, _, bounded)| *bounded).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl TypeParamNamer {
    fn type_param_name(&self, ty: Ty) -> Option<String> {
        ty.strip_prefix('?').map(str::to_owned)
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
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ImplParamFinder {
    fn impl_param(
        &self,
        #[implicit] impl_params: &Vec<(&'static str, &'static str)>,
        impl_did: DefId,
        param: DefId,
    ) -> Option<Ty> {
        impl_params
            .contains(&(impl_did, param))
            .then(|| param_type(param))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl HeldTypeRecognizer {
    fn holds_type(&self, ty: Ty, held: Ty) -> bool {
        let mut parts = ty.split(['<', '>', ',', ' ']);
        parts.any(|part| part == held)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl BlanketTraitRecognizer {
    /// A consumer trait and a provider trait have an impl for a type parameter too.
    fn is_blanket_trait(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> bool {
        let mut found = traits.iter();
        found.any(|declared| declared.path == trait_did && declared.kind != Kind::Plain)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTraitFunctionType.{TraitFunction = TraitFunction<ProgramCx>})]
impl TraitFunctionLister {
    fn trait_functions(&self, #[implicit] traits: &Vec<Trait>, name: &str) -> Vec<TraitFunction> {
        let functions = traits
            .iter()
            .filter_map(|declared| function_of(declared, name));
        functions.collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl CallTraitFinder {
    fn call_traits(
        &self,
        #[implicit] traits: &Vec<Trait>,
        method: &str,
    ) -> Vec<(DefId, DefId, CallTrait)> {
        let of_kind = |accepts: fn(Kind) -> bool, kind: CallTrait| {
            traits
                .iter()
                .filter(move |declared| accepts(declared.kind))
                .filter_map(|declared| function_of(declared, method))
                .filter(|function| function.has_receiver)
                .map(move |function| (function.trait_did, function.function, kind))
        };
        let consumers = of_kind(
            |kind| matches!(kind, Kind::Consumer(_)),
            CallTrait::Consumer,
        );
        let blanket = of_kind(|kind| kind == Kind::Blanket, CallTrait::Blanket);
        consumers.chain(blanket).collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasSpanType.{Span = ByteRange})]
impl DefinitionLocator {
    fn definition_span(&self, #[implicit] traits: &Vec<Trait>, item: DefId) -> Span {
        let mut found = traits.iter().filter(|declared| declared.path == item);
        found.next().expect("the trait is declared").at
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TraitParamLister {
    fn trait_params(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> Vec<TraitParam> {
        let mut found = traits.iter().filter(|declared| declared.path == trait_did);
        found.next().expect("the trait is declared").params.clone()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasCallType.{Call = usize}, HasDefIdType.{DefId = &'static str})]
impl CallScopeReader {
    fn is_in_scope_at(
        &self,
        #[implicit] in_scope: &Vec<(usize, &'static str)>,
        trait_did: DefId,
        call: Call,
    ) -> bool {
        in_scope.contains(&(call, trait_did))
    }
}

/// Only the question that the program lists has an answer.
#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasCallType.{Call = usize},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
)]
impl FixedArgumentReader {
    fn fixed_arguments(
        &self,
        #[implicit] fixed: &Vec<Fixed>,
        call: Call,
        function: DefId,
        leading: &[Ty],
        skip_receiver: bool,
    ) -> Vec<Option<Ty>> {
        let mut found = fixed.iter().filter(|fixed| {
            (fixed.call, fixed.function, fixed.skip_receiver) == (call, function, skip_receiver)
                && fixed.leading == leading
        });
        let Some(fixed) = found.next() else {
            panic!("the call {call} of `{function}` on {leading:?}, skip {skip_receiver}");
        };
        fixed.arguments.clone()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl TraitBoundPrinter {
    fn print_trait_bound(
        &self,
        #[implicit] traits: &Vec<Trait>,
        trait_did: DefId,
        name: Option<&str>,
        arguments: &[Option<Ty>],
    ) -> String {
        let mut found = traits.iter().filter(|declared| declared.path == trait_did);
        let params = &found.next().expect("the trait is declared").params;
        assert_eq!(
            params.len(),
            arguments.len(),
            "one argument for each parameter"
        );
        let written: Vec<_> = std::iter::zip(params, arguments)
            .map(|(param, argument)| argument.unwrap_or(&param.name))
            .collect();
        let name = name.map_or_else(|| last_segment(trait_did), str::to_owned);
        if written.is_empty() {
            name
        } else {
            format!("{name}<{}>", written.join(", "))
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl MacroImplRecognizer {
    fn is_definition_impl(
        &self,
        #[implicit] definition_impls: &Vec<&'static str>,
        impl_did: DefId,
    ) -> bool {
        definition_impls.contains(&impl_did)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl MisusedDependencyRecognizer {
    fn names_provider_trait_in_uses(
        &self,
        #[implicit] misused: &Vec<(&'static str, &'static str)>,
        impl_did: DefId,
        provider_did: DefId,
    ) -> bool {
        misused.contains(&(impl_did, provider_did))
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
        let mut found = traits.iter().filter(|declared| declared.path == trait_did);
        match found.next()?.kind {
            Kind::Consumer(provider) => Some(provider),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ComponentKeyReader {
    fn component_key_of(&self, #[implicit] traits: &Vec<Trait>, trait_did: DefId) -> Option<Ty> {
        let mut found = traits.iter().filter(|declared| declared.path == trait_did);
        (found.next()?.kind == Kind::Provider).then_some("Key")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        last_segment(item)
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

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl NameScopeChecker {
    fn is_in_scope_as(
        &self,
        #[implicit] module_names: &Vec<(&'static str, &'static str, &'static str)>,
        #[implicit] block_names: &Vec<(&'static str, &'static str, &'static str)>,
        item: DefId,
        name: &str,
        owner: DefId,
    ) -> bool {
        let mut names = module_names.iter().chain(block_names);
        names.any(|&(of, named, written)| (of, named, written) == (owner, item, name))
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
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.DefIdTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.TyTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.SpanTypeProviderComponent: UseType<ByteRange>,
        @cargo_cgp.undeclared_traits: AnswerFromProgram,
        CallTypeProviderComponent: UseType<usize>,
        ByteRangeReaderComponent: ReadRange,
        [
            BodyCallListerComponent,
            ImplHeaderReaderComponent,
            BoundedTypeListerComponent,
            TypeParamNamerComponent,
            ParamRecognizerComponent,
            CallTraitFinderComponent,
            DefinitionLocatorComponent,
            TraitParamListerComponent,
            MacroImplRecognizerComponent,
            MisusedDependencyRecognizerComponent,
            ProviderTraitFinderComponent,
            ComponentKeyReaderComponent,
            ItemNamerComponent,
            ScopeNamerComponent,
            NameScopeCheckerComponent,
            OwnNameTyPrinterComponent,
        ]: AnswerFromProgram,
    }
}
