//! A program with getters, given as lists, in place of the compiler.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_facts::{
    BorrowShapeReader, BorrowShapeReaderComponent, DefIdTypeProviderComponent, HasDefIdType,
    HasSpanType, HasTyType, ItemNamer, ItemNamerComponent, ParamRecognizer,
    ParamRecognizerComponent, SpanTypeProviderComponent, TyRenderer, TyRendererComponent,
    TyTypeProviderComponent,
};
use cargo_cgp_getters::{
    CopiedReturn, CopiedReturnLister, CopiedReturnListerComponent, CopyChecker,
    CopyCheckerComponent, GetterParam, HasCopiedReturnType, HasMethodParamType, MethodParam,
    MethodParamLister, MethodParamListerComponent,
};
use cgp::prelude::*;

/// What the compiler says of a program. A place is its name, a method its path, and a type its
/// text, in which each generic parameter begins with a `?`.
#[derive(Clone, HasField)]
pub struct ProgramCx {
    /// The methods that copy their return, each with the macro call that wrote the copy.
    pub copied: Vec<(&'static str, CopiedReturn<ProgramCx>)>,
    /// The types that are `Copy`.
    pub copy_types: Vec<&'static str>,
}

/// The macro call of the test programs.
pub const CARET: &str = "#[cgp_auto_getter]";

/// The method `method` that copies a `return_ty`, in the code of the macro call at [`CARET`].
pub fn copied(
    method: &'static str,
    return_ty: Option<&'static str>,
) -> (&'static str, CopiedReturn<ProgramCx>) {
    (CARET, CopiedReturn::<ProgramCx> { method, return_ty })
}

/// Answers each fact from the lists.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str}, HasCopiedReturnType.{open CopiedReturn})]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl CopiedReturnLister {
    fn copied_returns_at(
        &self,
        #[implicit] copied: &Vec<(&'static str, CopiedReturn)>,
        caret: Span,
    ) -> Vec<CopiedReturn> {
        let at_caret = copied.iter().filter(|(place, _)| *place == caret);
        at_caret.map(|(_, copied)| *copied).collect()
    }
}

/// The parameters of every getter of the program, `&mut self` and a tag, as the decision reports
/// them.
pub fn reported_params() -> Vec<GetterParam> {
    [("self", "&mut Self", true), ("_tag", "Tag", false)]
        .map(|(name, ty, is_mut_ref)| GetterParam {
            name: name.to_owned(),
            ty: format!("written {ty}"),
            is_mut_ref,
        })
        .to_vec()
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
#[use_type(HasMethodParamType.{open MethodParam})]
impl MethodParamLister {
    fn method_params(&self, _method: DefId) -> Vec<MethodParam> {
        [("self", "&mut Self", true), ("_tag", "Tag", false)]
            .map(|(name, ty, is_mut_ref)| MethodParam {
                name: name.to_owned(),
                ty,
                is_mut_ref,
            })
            .to_vec()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl CopyChecker {
    fn is_copy(&self, #[implicit] copy_types: &Vec<&'static str>, ty: Ty) -> bool {
        assert!(!ty.contains('?'), "`{ty}` is settled by a use alone");
        copy_types.contains(&ty)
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
        let (_, name) = item.rsplit_once("::").unwrap_or(("", item));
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

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl BorrowShapeReader {
    fn borrow_shape(&self, ty: Ty) -> BorrowShape {
        match ty {
            "String" => BorrowShape::Str,
            "Option<String>" => BorrowShape::OptionStr,
            _ => BorrowShape::Ref,
        }
    }
}

delegate_components! {
    ProgramCx {
        [
            SpanTypeProviderComponent,
            DefIdTypeProviderComponent,
            TyTypeProviderComponent,
        ]: UseType<&'static str>,
        [
            CopiedReturnListerComponent,
            CopyCheckerComponent,
            MethodParamListerComponent,
            ParamRecognizerComponent,
            ItemNamerComponent,
            TyRendererComponent,
            BorrowShapeReaderComponent,
        ]: AnswerFromProgram,
    }
}
