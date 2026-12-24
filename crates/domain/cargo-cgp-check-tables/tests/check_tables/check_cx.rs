//! A program with check tables, given as lists, in place of the compiler.

use cargo_cgp_check_tables::{
    CheckForm, CheckImpl, CheckImplFinder, CheckImplFinderComponent, HasCheckImplType,
    ParameterizedComponentRecognizer, ParameterizedComponentRecognizerComponent,
    PassingParamsLister, PassingParamsListerComponent,
};
use cargo_cgp_facts::{
    DefIdTypeProviderComponent, HasSpanType, HasTyType, OwnNameTyPrinter,
    OwnNameTyPrinterComponent, SourceTextReader, SourceTextReaderComponent,
    SpanTypeProviderComponent, TyTypeProviderComponent,
};
use cgp::prelude::*;

/// The place of the one check in a program.
pub const ENTRY: &str = "the entry";

/// What the compiler says of a program with one check. A definition and a place are their own
/// names, and a type is the path that it is written by.
#[derive(Clone, HasField)]
pub struct CheckCx {
    /// The impl of the check, which stands at [`ENTRY`].
    pub check: CheckImpl<CheckCx>,
    /// The components that take parameters, by their keys.
    pub parameterized: Vec<&'static str>,
    /// The parameters that the context can use the component of the check at.
    pub passing: Vec<&'static str>,
    /// The text at [`ENTRY`].
    pub entry_text: Option<&'static str>,
}

/// A program that checks `shop::ShowerComponent`, a component with a parameter, on `shop::App`
/// without naming one, where the parameters `passing` would do.
pub fn unit_check(passing: &[&'static str]) -> CheckCx {
    CheckCx {
        check: CheckImpl::<CheckCx> {
            impl_did: "the check",
            context: "shop::App",
            component: "shop::ShowerComponent",
            params: None,
            form: Some(CheckForm::CheckComponents),
        },
        parameterized: vec!["shop::ShowerComponent"],
        passing: passing.to_vec(),
        entry_text: Some("ShowerComponent"),
    }
}

/// Answers each fact from the values above.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str}, HasCheckImplType.{open CheckImpl})]
impl CheckImplFinder {
    fn check_impl_at(&self, #[implicit] check: &CheckImpl, span: Span) -> Option<CheckImpl> {
        (span == ENTRY).then(|| check.clone())
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl ParameterizedComponentRecognizer {
    fn takes_params(&self, #[implicit] parameterized: &Vec<&'static str>, key: Ty) -> bool {
        parameterized.contains(&key)
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str}, HasCheckImplType.{open CheckImpl})]
impl PassingParamsLister {
    fn passing_params(
        &self,
        #[implicit] passing: &Vec<&'static str>,
        _check: &CheckImpl,
    ) -> Vec<Ty> {
        passing.clone()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl OwnNameTyPrinter {
    fn print_ty_by_own_name(&self, ty: Ty) -> String {
        let (_, name) = ty.rsplit_once("::").unwrap_or(("", ty));
        name.to_owned()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str})]
impl SourceTextReader {
    fn source_text(
        &self,
        #[implicit] entry_text: &Option<&'static str>,
        _span: Span,
    ) -> Option<String> {
        entry_text.map(str::to_owned)
    }
}

delegate_components! {
    CheckCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<&'static str>,
        [
            CheckImplFinderComponent,
            ParameterizedComponentRecognizerComponent,
            PassingParamsListerComponent,
            OwnNameTyPrinterComponent,
            SourceTextReaderComponent,
        ]: AnswerFromProgram,
    }
}
