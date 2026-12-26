//! A program with check tables, given as lists, in place of the compiler.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_check_tables::{
    CheckForm, CheckImpl, CheckImplFinder, CheckImplFinderComponent, CheckImplReader,
    CheckImplReaderComponent, HasCheckImplType, ParameterizedComponentRecognizer,
    ParameterizedComponentRecognizerComponent, PassingParamsLister, PassingParamsListerComponent,
    RepeatedWiringRecognizer, RepeatedWiringRecognizerComponent, TableCheckRecognizer,
    TableCheckRecognizerComponent,
};
use cargo_cgp_facts::{
    ByteRangeReader, ByteRangeReaderComponent, DefIdTypeProviderComponent, HasDefIdType,
    HasLocalImplType, HasSpanType, HasTyType, ItemNamer, ItemNamerComponent, KeyedTraitFinder,
    KeyedTraitFinderComponent, LifetimeTyPrinter, LifetimeTyPrinterComponent, LocalImpl,
    LocalImplLister, LocalImplListerComponent, OwnNameTyPrinter, OwnNameTyPrinterComponent,
    ProjectionResolver, ProjectionResolverComponent, SourceTextReader, SourceTextReaderComponent,
    SpanTypeProviderComponent, TyTypeProviderComponent,
};
use cgp::prelude::*;

/// The place of the one check that fails in a program.
pub const ENTRY: &str = "the entry";
/// The place of an impl that conflicts with an earlier one.
pub const CONFLICT: &str = "the later impl";
/// The place of the earlier impl of that conflict.
pub const EARLIER: &str = "the earlier impl";

/// An impl that stands at [`CONFLICT`] or at [`EARLIER`].
#[derive(Clone)]
pub struct PlacedImpl {
    /// The name of the impl.
    pub impl_did: &'static str,
    /// The trait that it implements.
    pub trait_did: &'static str,
    /// The check that it stands for, when it is one.
    pub check: Option<CheckImpl<CheckCx>>,
    /// Whether a check macro of CGP's wrote it.
    pub is_of_table: bool,
}

/// What the compiler says of a program with one check that fails, and with conflicting impls. A
/// definition and a place are their own names, and a type is the path that it is written by.
#[derive(Clone, HasField)]
pub struct CheckCx {
    /// The impl of the check, which stands at [`ENTRY`].
    pub check: CheckImpl<CheckCx>,
    /// Whether a check macro of CGP's wrote that impl.
    pub is_check_of_table: bool,
    /// The checks that stand at [`ENTRY`] after it.
    pub beside: Vec<PlacedImpl>,
    /// The components, by their keys.
    pub keys: Vec<&'static str>,
    /// The associated types, each with the type that it stands for when the program settles it.
    pub associated: Vec<(&'static str, Option<&'static str>)>,
    /// The components that take parameters, by their keys.
    pub parameterized: Vec<&'static str>,
    /// The parameters that the context can use the component of the check at.
    pub passing: Vec<&'static str>,
    /// The text at [`ENTRY`].
    pub entry_text: Option<&'static str>,
    /// The impls at [`CONFLICT`], in the order of the program.
    pub placed: Vec<PlacedImpl>,
    /// The impls at [`EARLIER`], in the order of the program.
    pub earlier: Vec<PlacedImpl>,
    /// The impls of the checks whose entry is wired twice, by their names.
    pub wired_twice: Vec<&'static str>,
}

/// The check of `component` at `params` on `context`, by an impl of the name `impl_did` that a
/// `check_components!` table gives.
pub fn table_check(
    impl_did: &'static str,
    context: &'static str,
    component: &'static str,
    params: Option<&'static str>,
) -> PlacedImpl {
    PlacedImpl {
        impl_did,
        trait_did: "a trait",
        check: Some(CheckImpl::<CheckCx> {
            impl_did,
            context,
            component,
            params,
            form: Some(CheckForm::CheckComponents),
            times: 2,
        }),
        is_of_table: true,
    }
}

/// The check of `component` at the unit parameters on `context`, by an impl of the name `impl_did`
/// that the program writes itself.
pub fn hand_check(
    impl_did: &'static str,
    context: &'static str,
    component: &'static str,
) -> PlacedImpl {
    let mut found = table_check(impl_did, context, component, None);
    found.check.as_mut().expect("a check").form = None;
    found.is_of_table = false;
    found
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
            times: 2,
        },
        is_check_of_table: true,
        beside: Vec::new(),
        keys: vec!["shop::ShowerComponent"],
        associated: Vec::new(),
        parameterized: vec!["shop::ShowerComponent"],
        passing: passing.to_vec(),
        entry_text: Some("ShowerComponent"),
        placed: Vec::new(),
        earlier: Vec::new(),
        wired_twice: Vec::new(),
    }
}

/// Answers each fact from the values above.
pub struct AnswerFromProgram;

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasSpanType.{Span = &'static str},
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasCheckImplType.{open CheckImpl},
)]
impl CheckImplFinder {
    fn check_impls_at(
        &self,
        #[implicit] check: &CheckImpl,
        #[implicit] beside: &Vec<PlacedImpl>,
        span: Span,
    ) -> Vec<CheckImpl> {
        if span != ENTRY {
            return Vec::new();
        }
        let beside = beside.iter().filter_map(|placed| placed.check.clone());
        [check.clone()].into_iter().chain(beside).collect()
    }
}

/// A type that is not listed is no associated type, and stands for itself.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl ProjectionResolver {
    fn resolve_projection(
        &self,
        #[implicit] associated: &Vec<(&'static str, Option<&'static str>)>,
        ty: Ty,
    ) -> Option<Ty> {
        let known = associated.iter().find(|(name, _)| *name == ty);
        known.map_or(Some(ty), |&(_, stands_for)| stands_for)
    }
}

/// The provider trait of a component is named by its key.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl KeyedTraitFinder {
    fn provider_trait_keyed_by(
        &self,
        #[implicit] keys: &Vec<&'static str>,
        key: Ty,
    ) -> Option<DefId> {
        keys.contains(&key).then_some(key)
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

/// The bytes of [`CONFLICT`] and of [`EARLIER`] are their own, and every other place shares another
/// range.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasSpanType.{Span = &'static str})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        match span {
            CONFLICT => ByteRange { lo: 10, hi: 20 },
            EARLIER => ByteRange { lo: 1, hi: 5 },
            _ => ByteRange { lo: 30, hi: 40 },
        }
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasLocalImplType.{open LocalImpl},
)]
impl LocalImplLister {
    fn local_impls_at(
        &self,
        #[implicit] placed: &Vec<PlacedImpl>,
        #[implicit] earlier: &Vec<PlacedImpl>,
        range: ByteRange,
    ) -> Vec<LocalImpl> {
        let there: &[PlacedImpl] = match range {
            ByteRange { lo: 10, hi: 20 } => placed,
            ByteRange { lo: 1, hi: 5 } => earlier,
            _ => &[],
        };
        there
            .iter()
            .map(|found| LocalImpl {
                impl_did: found.impl_did,
                trait_did: found.trait_did,
                self_ty: "a type",
            })
            .collect()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasCheckImplType.{open CheckImpl},
)]
impl CheckImplReader {
    fn check_impl_of(
        &self,
        #[implicit] placed: &Vec<PlacedImpl>,
        #[implicit] earlier: &Vec<PlacedImpl>,
        impl_did: DefId,
    ) -> Option<CheckImpl> {
        let mut named = placed
            .iter()
            .chain(earlier)
            .filter(|found| found.impl_did == impl_did);
        named.next()?.check.clone()
    }
}

#[cgp_impl(AnswerFromProgram)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasCheckImplType.{open CheckImpl})]
impl TableCheckRecognizer {
    fn is_table_check(
        &self,
        #[implicit] check: &CheckImpl,
        #[implicit] is_check_of_table: &bool,
        #[implicit] beside: &Vec<PlacedImpl>,
        #[implicit] placed: &Vec<PlacedImpl>,
        #[implicit] earlier: &Vec<PlacedImpl>,
        impl_did: DefId,
    ) -> bool {
        let mut named = placed.iter().chain(earlier).chain(beside);
        (check.impl_did == impl_did && *is_check_of_table)
            || named.any(|found| found.impl_did == impl_did && found.is_of_table)
    }
}

/// A definition is its own name, after the last `::` of its path.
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
impl RepeatedWiringRecognizer {
    fn is_wired_twice(&self, #[implicit] wired_twice: &Vec<&'static str>, impl_did: DefId) -> bool {
        wired_twice.contains(&impl_did)
    }
}

/// Prints the whole path, which the other printer leaves out.
#[cgp_impl(AnswerFromProgram)]
#[use_type(HasTyType.{Ty = &'static str})]
impl LifetimeTyPrinter {
    fn print_ty_with_lifetimes(&self, ty: Ty) -> String {
        ty.to_owned()
    }
}

delegate_components! {
    CheckCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<&'static str>,
        [
            CheckImplFinderComponent,
            KeyedTraitFinderComponent,
            ProjectionResolverComponent,
            ParameterizedComponentRecognizerComponent,
            PassingParamsListerComponent,
            OwnNameTyPrinterComponent,
            SourceTextReaderComponent,
            ByteRangeReaderComponent,
            LocalImplListerComponent,
            CheckImplReaderComponent,
            TableCheckRecognizerComponent,
            RepeatedWiringRecognizerComponent,
            ItemNamerComponent,
            LifetimeTyPrinterComponent,
        ]: AnswerFromProgram,
    }
}
