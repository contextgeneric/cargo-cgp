//! A program with generic impls, given as lists, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_entry_generics::{
    EntryTrait, EntryTraitReader, EntryTraitReaderComponent, HasParamBoundType, HasParamImplType,
    ImplParam, ImplParamLister, ImplParamListerComponent, LifetimeEraser, LifetimeEraserComponent,
    NamedParamLister, NamedParamListerComponent, OwnNameNamespaceDescriber,
    OwnNameNamespaceDescriberComponent, ParamBinding, ParamBound, ParamBoundLister,
    ParamBoundListerComponent, ParamImpl, ParamImplLister, ParamImplListerComponent, ParamKind,
    ParamReplacer, ParamReplacerComponent, RedirectRecognizer, RedirectRecognizerComponent,
};
use cargo_cgp_facts::{
    ByteRangeReader, ByteRangeReaderComponent, DefIdTypeProviderComponent, DelegateReader,
    DelegateReaderComponent, HasDefIdType, HasSpanType, HasTyType, NamespaceRecognizer,
    NamespaceRecognizerComponent, OwnNameKeyDescriber, OwnNameKeyDescriberComponent,
    OwnNameTyPrinter, OwnNameTyPrinterComponent, ParamRecognizer, ParamRecognizerComponent,
    SpanTypeProviderComponent, TyTypeProviderComponent, TypeNamer, TypeNamerComponent,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

/// Every parameter that the programs of the tests declare. Its place here is its index.
const PARAMS: [(&str, ParamKind); 5] = [
    ("T", ParamKind::Type),
    ("U", ParamKind::Type),
    ("Provider", ParamKind::Type),
    ("N", ParamKind::Const),
    ("'a", ParamKind::Lifetime),
];

/// The parameter named `name`. Its place in the source follows from its index.
pub fn param(name: &str) -> ImplParam {
    let index = PARAMS.iter().position(|(known, _)| *known == name);
    let index = index.unwrap_or_else(|| panic!("no parameter is named `{name}`"));
    let lo = u32::try_from(index).expect("a small index");
    ImplParam {
        index: lo,
        name: name.to_owned(),
        range: ByteRange { lo, hi: lo + 1 },
        kind: PARAMS[index].1,
    }
}

/// The indices of the type and const parameters that `text` names.
fn named_in(text: &str) -> Vec<u32> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|word| PARAMS.iter().any(|(known, _)| known == word))
        .map(param)
        .filter(|found| found.kind != ParamKind::Lifetime)
        .map(|found| found.index)
        .collect()
}

/// One impl of a program. A definition and a type are their own names.
#[derive(Debug, Clone)]
pub struct ProgramImpl {
    /// The impl, by a name that no other impl has.
    pub name: &'static str,
    /// The trait, without its arguments.
    pub trait_name: &'static str,
    /// The first type among the trait's arguments.
    pub first_arg: Option<&'static str>,
    pub self_ty: &'static str,
    /// The parameters that the impl declares.
    pub declares: Vec<&'static str>,
    /// Its trait bounds, each a parameter and a trait.
    pub bounds: Vec<(&'static str, &'static str)>,
    /// Its bounds on associated types, each the types that it is on and the type that it gives.
    pub bindings: Vec<(&'static str, &'static str)>,
    /// What the entry maps its key to.
    pub delegate: Option<&'static str>,
}

/// The entry of `key` in the wiring of `shop::Person`, with the parameters `declares`, which maps
/// the key to `delegate`.
pub fn context_entry(
    declares: &[&'static str],
    key: &'static str,
    delegate: &'static str,
) -> ProgramImpl {
    ProgramImpl {
        name: "the entry",
        trait_name: "DelegateComponent",
        first_arg: Some(key),
        self_ty: "shop::Person",
        declares: declares.to_vec(),
        bounds: Vec::new(),
        bindings: Vec::new(),
        delegate: Some(delegate),
    }
}

/// The entry of `key` in `AppNamespace`, with the parameters `declares`, which maps the key to
/// `delegate`.
pub fn namespace_entry(
    declares: &[&'static str],
    key: &'static str,
    delegate: &'static str,
) -> ProgramImpl {
    ProgramImpl {
        trait_name: "AppNamespace",
        first_arg: None,
        self_ty: key,
        ..context_entry(declares, key, delegate)
    }
}

/// The impl of `IsProviderFor` beside `entry`, an entry of a context.
pub fn twin_of(entry: &ProgramImpl) -> ProgramImpl {
    ProgramImpl {
        name: "the twin",
        trait_name: "IsProviderFor",
        delegate: None,
        ..entry.clone()
    }
}

/// The impl of the provider trait `ShowImpl`, with the parameters `declares`.
pub fn provider_impl(declares: &[&'static str]) -> ProgramImpl {
    ProgramImpl {
        name: "the provider's impl",
        trait_name: "ShowImpl",
        first_arg: None,
        self_ty: "ShowWith<T>",
        declares: declares.to_vec(),
        bounds: Vec::new(),
        bindings: Vec::new(),
        delegate: None,
    }
}

/// `entry` as a loop `for <T, Provider> in ShopNamespace` writes it.
pub fn in_loop(entry: ProgramImpl) -> ProgramImpl {
    let mut declares = vec!["T", "Provider"];
    declares.extend(entry.declares);
    ProgramImpl {
        declares,
        bounds: vec![("T", "Sized"), ("T", "ShopNamespace")],
        bindings: vec![("T", "Provider")],
        ..entry
    }
}

/// What the compiler says of a program. Its impls stand in the order that the compiler lists them.
#[derive(Clone, Default, HasField)]
pub struct EntryCx {
    pub impls: Vec<ProgramImpl>,
}

/// The program that holds `impls`.
pub fn program(impls: Vec<ProgramImpl>) -> EntryCx {
    EntryCx { impls }
}

impl EntryCx {
    /// The impl named `name`.
    fn impl_named(&self, name: &str) -> &ProgramImpl {
        let mut impls = self.impls.iter();
        impls
            .find(|found| found.name == name)
            .expect("an impl of the program")
    }
}

/// Answers each fact from the impls, and from the form of a name.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str})]
impl ByteRangeReader {
    fn byte_range(&self, span: Span) -> ByteRange {
        param(span).range
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str}, HasParamImplType.{open ParamImpl})]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ParamImplLister {
    fn impls_with_param_at(
        &self,
        #[implicit] impls: &Vec<ProgramImpl>,
        span: Span,
    ) -> Vec<ParamImpl> {
        let declaring = impls.iter().filter(|found| found.declares.contains(&span));
        declaring
            .map(|found| ParamImpl {
                impl_did: found.name,
                trait_did: found.trait_name,
                self_ty: found.self_ty,
                first_arg: found.first_arg,
                header_params: [found.first_arg.unwrap_or_default(), found.self_ty]
                    .iter()
                    .flat_map(|ty| named_in(ty))
                    .collect(),
                param: param(span),
            })
            .collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasParamBoundType.{open ParamBound})]
impl ParamBoundLister for EntryCx {
    fn param_bounds(&self, impl_did: DefId) -> Vec<ParamBound> {
        let bounds = &self.impl_named(impl_did).bounds;
        bounds
            .iter()
            .map(|&(name, trait_did)| ParamBound {
                param: param(name).index,
                name: name.to_owned(),
                trait_did,
            })
            .collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ImplParamLister for EntryCx {
    fn impl_params(&self, impl_did: DefId) -> Vec<ImplParam> {
        let declares = &self.impl_named(impl_did).declares;
        declares.iter().map(|name| param(name)).collect()
    }

    fn param_bindings(&self, impl_did: DefId) -> Vec<ParamBinding> {
        let bindings = &self.impl_named(impl_did).bindings;
        bindings
            .iter()
            .map(|(on, gives)| ParamBinding {
                inputs: named_in(on),
                outputs: named_in(gives),
            })
            .collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl DelegateReader for EntryCx {
    fn delegate_of(&self, impl_did: DefId) -> Option<Ty> {
        self.impl_named(impl_did).delegate
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl NamedParamLister {
    fn params_named_in(&self, ty: Ty) -> Vec<u32> {
        named_in(ty)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ParamReplacer {
    fn replace_param(&self, ty: Ty, _impl_did: DefId, index: u32, value: Ty) -> Ty {
        assert_eq!(index, param("T").index, "the tests replace `T` alone");
        ty.replace('T', value).leak()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl EntryTraitReader {
    fn entry_trait(&self, trait_did: DefId) -> Option<EntryTrait> {
        match trait_did {
            "DelegateComponent" => Some(EntryTrait::Table),
            "IsProviderFor" => Some(EntryTrait::Marker),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl NamespaceRecognizer {
    /// The trait of a wiring table has the form of a namespace, so the compiler's context takes it
    /// for one too.
    fn is_namespace(&self, trait_did: DefId) -> bool {
        trait_did.ends_with("Namespace") || trait_did == "DelegateComponent"
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl RedirectRecognizer {
    fn is_redirect(&self, delegate: Ty) -> bool {
        delegate.starts_with("RedirectLookup<")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        let is_param = PARAMS.iter().any(|(known, _)| *known == ty);
        (!is_param && !ty.starts_with('(')).then(|| ty.to_owned())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl ParamRecognizer {
    fn is_type_param(&self, ty: Ty) -> bool {
        ["T", "U", "Provider"].contains(&ty)
    }

    fn holds_param(&self, ty: Ty) -> bool {
        !named_in(ty).is_empty() || ty.contains("'a")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl OwnNameKeyDescriber {
    fn describe_key_by_own_name(&self, key: Ty, _impl_did: DefId) -> Option<WiringKey> {
        let text = key.to_owned();
        if key == "T" {
            Some(WiringKey::Blanket("AppNamespace".to_owned()))
        } else if key.starts_with('@') {
            Some(WiringKey::Path(text))
        } else if !named_in(key).is_empty() {
            None
        } else if key.ends_with("Component") {
            Some(WiringKey::Component(text))
        } else {
            Some(WiringKey::Type(text))
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl OwnNameTyPrinter {
    fn print_ty_by_own_name(&self, ty: Ty) -> String {
        ty.replace("shop::", "")
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl OwnNameNamespaceDescriber for EntryCx {
    fn describe_namespace_by_own_name(&self, impl_did: DefId) -> String {
        self.impl_named(impl_did).trait_name.to_owned()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl LifetimeEraser {
    fn erase_lifetimes(&self, ty: Ty) -> Ty {
        ty.replace("'static", "'_").leak()
    }
}

delegate_components! {
    EntryCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<&'static str>,
        [
            ByteRangeReaderComponent,
            ParamImplListerComponent,
            ParamBoundListerComponent,
            ImplParamListerComponent,
            DelegateReaderComponent,
            NamedParamListerComponent,
            ParamReplacerComponent,
            EntryTraitReaderComponent,
            NamespaceRecognizerComponent,
            RedirectRecognizerComponent,
            TypeNamerComponent,
            ParamRecognizerComponent,
            OwnNameKeyDescriberComponent,
            OwnNameTyPrinterComponent,
            OwnNameNamespaceDescriberComponent,
            LifetimeEraserComponent,
        ]: AnswerFromProgram,
    }
}
