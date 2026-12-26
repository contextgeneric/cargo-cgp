//! A program with getters, given as lists, in place of the compiler.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_facts::{
    BorrowShapeReader, BorrowShapeReaderComponent, DefIdTypeProviderComponent, HasDefIdType,
    HasSpanType, HasTyType, ItemNamer, ItemNamerComponent, SpanTypeProviderComponent, TyRenderer,
    TyRendererComponent, TyTypeProviderComponent,
};
use cargo_cgp_getters::{
    CopiedReturn, CopiedReturnLister, CopiedReturnListerComponent, CopyAnswer, GetterParam,
    HasCopiedReturnType, HasMethodParamType, MethodParam, MethodParamLister,
    MethodParamListerComponent, MissingCopy, ReturnCopyChecker, ReturnCopyCheckerComponent,
};
use cgp::prelude::*;

/// What the compiler says of a program. A place is its name, a method its path, and a type its
/// text, in which each generic parameter begins with a `?` and an own type of the trait with a `!`.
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
    let copied = CopiedReturn::<ProgramCx> {
        method,
        body: "the impl's method",
        return_ty,
    };
    (CARET, copied)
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

/// Finds the open types by their first character. A `Vec` is not `Copy` in any case.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
#[use_type(HasCopiedReturnType.{open CopiedReturn, open CopyAnswer})]
impl ReturnCopyChecker {
    fn return_copy(
        &self,
        #[implicit] copy_types: &Vec<&'static str>,
        copied: CopiedReturn,
    ) -> CopyAnswer {
        let ty = copied
            .return_ty
            .expect("a type with a lifetime of a call is not asked about");
        let parts = ty.split(['<', '>', '(', ')', ',', ' ']);
        let missing: Vec<_> = parts
            .filter_map(|part| match part.chars().next()? {
                '?' => Some(MissingCopy::<ProgramCx>::Of(part)),
                '!' => Some(MissingCopy::<ProgramCx>::OwnType(part)),
                _ => None,
            })
            .collect();
        if copy_types.contains(&ty) {
            CopyAnswer::Copies
        } else if missing.is_empty() || ty.starts_with("Vec") {
            CopyAnswer::Never
        } else {
            CopyAnswer::WithBounds(missing)
        }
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
            ReturnCopyCheckerComponent,
            MethodParamListerComponent,
            ItemNamerComponent,
            TyRendererComponent,
            BorrowShapeReaderComponent,
        ]: AnswerFromProgram,
    }
}
