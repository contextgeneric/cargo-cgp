//! A program with the bodies of functions, given as lists, in place of the compiler.

use cargo_cgp_body_mistakes::{
    BodySite, ErrorCall, ErrorCallKind, ErrorCallLister, ErrorCallListerComponent,
    ErrorTraitRecognizer, ErrorTraitRecognizerComponent, FormattingChecker,
    FormattingCheckerComponent, HasBodySiteType, HasErrorBodyTypes, HasLogFieldType,
    HasWrittenAliasType, LifetimeNamer, LifetimeNamerComponent, LogField, LogFieldLister,
    LogFieldListerComponent, LogKeyLister, LogKeyListerComponent, LogValueChecker,
    LogValueCheckerComponent, MatchedErrorReader, MatchedErrorReaderComponent, QuestionMark,
    QuestionMarkLister, QuestionMarkListerComponent, RaisedBy, RaisedSourceLister,
    RaisedSourceListerComponent, ReturnedErrorReader, ReturnedErrorReaderComponent, SourceError,
    WrittenAlias, WrittenAliasReader, WrittenAliasReaderComponent,
};
use cargo_cgp_facts::{
    CallTypeProviderComponent, DefIdTypeProviderComponent, HasCallType, HasDefIdType,
    HasImplHeaderType, HasSpanType, HasTyType, ImplHeader, ImplHeaderReader,
    ImplHeaderReaderComponent, ItemNamer, ItemNamerComponent, MacroImplRecognizer,
    MacroImplRecognizerComponent, ParamRecognizer, ParamRecognizerComponent,
    SpanTypeProviderComponent, TyRenderer, TyRendererComponent, TyTypeProviderComponent,
    TypeParamNamer, TypeParamNamerComponent,
};
use cgp::prelude::*;

/// What the compiler says of a program. A place is its name, and a definition its path. A type is
/// its text: a type parameter begins with a `?`, an associated type is `<Type as path>::path`, and
/// a hidden type begins with `impl `.
#[derive(Clone, Default, HasField)]
pub struct ProgramCx {
    /// The `?`s, each with its place.
    pub marks: Vec<(&'static str, QuestionMark<ProgramCx>)>,
    /// The calls that raise or wrap an error, each with a place that it overlaps.
    pub calls: Vec<(&'static str, ErrorCall<ProgramCx>)>,
    /// The error of the `match` around a call, by the call's number.
    pub matched: Vec<(usize, &'static str)>,
    /// The error that a function returns.
    pub returned: Vec<(&'static str, &'static str)>,
    /// The sources that the bounds of an impl raise, and whether by the trait with a context.
    pub raised: Vec<(&'static str, bool, &'static str)>,
    /// The log fields, each with the place of its call.
    pub fields: Vec<(&'static str, LogField<ProgramCx>)>,
    /// The keys of the log calls, each with the place of the call.
    pub keys: Vec<(&'static str, Vec<&'static str>)>,
    /// The types that can be logged in a function.
    pub log_values: Vec<(&'static str, &'static str)>,
    /// The types that implement `Debug`.
    pub debug: Vec<&'static str>,
    /// The types that implement `Display`.
    pub display: Vec<&'static str>,
}

/// The place that the errors of the test programs are at.
pub const CARET: &str = "the caret";
/// The function of the test programs.
pub const FUNCTION: &str = "shop::parse_port";
/// The impl that a macro of CGP wrote for [`FUNCTION`].
pub const HOST: &str = "the impl of a definition";
/// The impl of a provider, whose context is an argument.
pub const PROVIDER: &str = "the impl of a provider";
/// The impl of a provider for a type of the program.
pub const CONCRETE_PROVIDER: &str = "the impl of a provider for `App`";
/// An impl that the program wrote.
pub const BY_HAND: &str = "an impl by hand";
/// The context's abstract error.
pub const ABSTRACT: &str = "<?Self as cgp::HasErrorType>::cgp::Error";
/// A foreign error.
pub const FOREIGN: &str = "ParseIntError";
/// A foreign error that borrows.
pub const BORROWING: &str = "Misread<'_>";

/// A place in [`FUNCTION`] itself, with `impl_did` around it.
pub fn site(impl_did: Option<&'static str>) -> BodySite<ProgramCx> {
    BodySite::<ProgramCx> {
        function: FUNCTION,
        impl_did,
        in_closure: false,
        takes_context: true,
    }
}

/// Answers each fact from the lists.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasSpanType.{Span = &'static str},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasCallType.{Call = usize},
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open QuestionMark},
)]
impl QuestionMarkLister {
    fn question_marks_at(
        &self,
        #[implicit] marks: &Vec<(&'static str, QuestionMark)>,
        caret: Span,
    ) -> Vec<QuestionMark> {
        at(marks, caret).copied().collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasSpanType.{Span = &'static str},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasCallType.{Call = usize},
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open ErrorCall},
)]
impl ErrorCallLister {
    fn error_calls_at(
        &self,
        #[implicit] calls: &Vec<(&'static str, ErrorCall)>,
        caret: Span,
    ) -> Vec<ErrorCall> {
        at(calls, caret).copied().collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasCallType.{Call = usize}, HasTyType.{Ty = &'static str})]
impl MatchedErrorReader {
    fn matched_error(
        &self,
        #[implicit] matched: &Vec<(usize, &'static str)>,
        call: Call,
    ) -> Option<Ty> {
        matched
            .iter()
            .find(|(of, _)| *of == call)
            .map(|(_, error)| *error)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ReturnedErrorReader {
    fn returned_error(
        &self,
        #[implicit] returned: &Vec<(&'static str, &'static str)>,
        function: DefId,
    ) -> Option<Ty> {
        at(returned, function).copied().next()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ErrorTraitRecognizer {
    fn is_error_type_trait(&self, trait_did: DefId) -> bool {
        trait_did == "cgp::HasErrorType"
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl RaisedSourceLister {
    fn raised_sources(
        &self,
        #[implicit] raised: &Vec<(&'static str, bool, &'static str)>,
        impl_did: DefId,
        with_context: bool,
    ) -> Vec<Ty> {
        let declared = raised.iter();
        declared
            .filter(|(of, by, _)| (*of, *by) == (impl_did, with_context))
            .map(|(_, _, source)| *source)
            .collect()
    }
}

/// Only [`BORROWING`] has a lifetime.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl LifetimeNamer {
    fn with_named_lifetimes(&self, source: Ty) -> Option<(Vec<String>, Ty)> {
        (source == BORROWING).then(|| (vec!["'a".to_owned()], "Misread<'a>"))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasSpanType.{Span = &'static str},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasBodySiteType.{open BodySite},
    HasLogFieldType.{open LogField},
)]
impl LogFieldLister {
    fn log_fields_at(
        &self,
        #[implicit] fields: &Vec<(&'static str, LogField)>,
        caret: Span,
    ) -> Vec<LogField> {
        at(fields, caret).copied().collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str})]
impl LogKeyLister {
    fn log_keys_at(
        &self,
        #[implicit] keys: &Vec<(&'static str, Vec<&'static str>)>,
        caret: Span,
    ) -> Vec<Vec<String>> {
        at(keys, caret)
            .map(|keys| keys.iter().map(|key| (*key).to_owned()).collect())
            .collect()
    }
}

/// Panics on a type outside the precondition, as the compiler does. Such a type is written with a
/// `'_` here.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl LogValueChecker {
    fn is_log_value(
        &self,
        #[implicit] log_values: &Vec<(&'static str, &'static str)>,
        ty: Ty,
        function: DefId,
    ) -> bool {
        assert!(!ty.contains("'_"), "`{ty}` is outside the precondition");
        log_values.contains(&(function, ty))
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl FormattingChecker {
    fn implements_debug(&self, #[implicit] debug: &Vec<&'static str>, ty: Ty) -> bool {
        debug.contains(&ty)
    }

    fn implements_display(&self, #[implicit] display: &Vec<&'static str>, ty: Ty) -> bool {
        display.contains(&ty)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasWrittenAliasType.{open WrittenAlias},
)]
impl WrittenAliasReader {
    fn written_alias(&self, ty: Ty) -> Option<WrittenAlias> {
        if ty.starts_with("impl ") {
            return Some(WrittenAlias::Other);
        }
        let (owner, item) = ty.strip_prefix('<')?.rsplit_once(">::")?;
        let (self_ty, trait_did) = owner.rsplit_once(" as ")?;
        Some(WrittenAlias::Associated {
            item,
            trait_did,
            self_ty,
        })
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

/// Every impl of the program is for the context `?Self` and takes another parameter, apart from the
/// provider for a type of the program.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
#[use_type(HasImplHeaderType.{open ImplHeader})]
impl ImplHeaderReader {
    fn impl_header(&self, impl_did: DefId) -> ImplHeader {
        let (self_type, first_argument) = match impl_did {
            PROVIDER => ("shop::AskPort", "?Self"),
            CONCRETE_PROVIDER => ("shop::AskPort", "shop::App"),
            _ => ("?Self", "?Other"),
        };
        ImplHeader {
            trait_did: "shop::PortParser",
            self_type,
            first_argument: Some(first_argument),
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl MacroImplRecognizer {
    fn is_definition_impl(&self, impl_did: DefId) -> bool {
        impl_did == HOST
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        let (_, name) = item.rsplit_once("::").expect("a definition has a path");
        name.to_owned()
    }
}

/// Marks the text, so a test sees that the type is written for a message.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl TyRenderer {
    fn render_ty(&self, ty: Ty) -> String {
        format!("written {ty}")
    }
}

/// The values of `list` whose name is `name`, in their order.
fn at<'a, Value>(
    list: &'a [(&'static str, Value)],
    name: &'a str,
) -> impl Iterator<Item = &'a Value> {
    list.iter()
        .filter(move |(place, _)| *place == name)
        .map(|(_, value)| value)
}

/// The call number `call` of `kind` at [`CARET`], over `length` bytes in `site`.
pub fn call(
    call: usize,
    kind: ErrorCallKind,
    length: u32,
    site: BodySite<ProgramCx>,
) -> (&'static str, ErrorCall<ProgramCx>) {
    (
        CARET,
        ErrorCall::<ProgramCx> {
            call,
            site,
            kind,
            length,
        },
    )
}

/// The field at `position` of a log call at [`CARET`], in the impl of a definition.
pub fn field(position: usize, ty: Option<&'static str>) -> (&'static str, LogField<ProgramCx>) {
    (
        CARET,
        LogField::<ProgramCx> {
            site: site(Some(HOST)),
            position,
            ty,
        },
    )
}

/// The report on the source `ty` that a call can name.
pub fn named(ty: &str) -> SourceError {
    SourceError {
        ty: format!("written {ty}"),
        raised_by: RaisedBy::NamedType,
    }
}

/// The `?` at [`CARET`] on a `Result` with `error`, in `site`.
pub fn mark(
    site: BodySite<ProgramCx>,
    error: Option<&'static str>,
) -> (&'static str, QuestionMark<ProgramCx>) {
    (CARET, QuestionMark::<ProgramCx> { site, error })
}

delegate_components! {
    ProgramCx {
        [
            SpanTypeProviderComponent,
            DefIdTypeProviderComponent,
            TyTypeProviderComponent,
        ]: UseType<&'static str>,
        CallTypeProviderComponent: UseType<usize>,
        [
            QuestionMarkListerComponent,
            ErrorCallListerComponent,
            MatchedErrorReaderComponent,
            ReturnedErrorReaderComponent,
            ErrorTraitRecognizerComponent,
            RaisedSourceListerComponent,
            LifetimeNamerComponent,
            LogFieldListerComponent,
            LogKeyListerComponent,
            LogValueCheckerComponent,
            FormattingCheckerComponent,
            WrittenAliasReaderComponent,
            ParamRecognizerComponent,
            TypeParamNamerComponent,
            ImplHeaderReaderComponent,
            MacroImplRecognizerComponent,
            ItemNamerComponent,
            TyRendererComponent,
        ]: AnswerFromProgram,
    }
}
