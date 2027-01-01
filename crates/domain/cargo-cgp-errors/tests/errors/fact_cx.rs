//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_errors::{
    FormatChecker, FormatCheckerComponent, FormatTrait, HasRaiserType, Raiser, RaiserEntryReader,
    RaiserEntryReaderComponent, RaiserReader, RaiserReaderComponent, TypeWithoutErrorFinder,
    TypeWithoutErrorFinderComponent, TypeWithoutKindFinder, TypeWithoutKindFinderComponent,
};
use cargo_cgp_facts::{
    DefIdTypeProviderComponent, HasDefIdType, HasTraitRefType, HasTyType, HasWiringEntryType,
    LocalTypeRecognizer, LocalTypeRecognizerComponent, RedirectReader, RedirectReaderComponent,
    TraitRefTypeProviderComponent, TyPrinter, TyPrinterComponent, TyRenderer, TyRendererComponent,
    TyTypeProviderComponent, WiringEntry, WiringEntryLister, WiringEntryListerComponent,
};
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A type, by its name.
    Named(&'static str),
    /// A redirect to a path, or to one that has no spelling.
    Redirect(Option<&'static str>),
    /// A list of one type, which a message writes as a macro and the compiler does not.
    List(&'static str),
}

/// An obligation of a test's program: a type, a trait, and the context that the trait takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestBound {
    pub ty: TestTy,
    pub trait_name: &'static str,
    pub context: TestTy,
}

/// A program, as lists.
#[derive(Default, HasField)]
pub struct TestFactCx {
    /// The types that the program defines.
    pub local: Vec<&'static str>,
    /// The types with an `Error` impl, each with the type that the impl needs the trait of, or
    /// none where it needs something else.
    pub unmet: Vec<(&'static str, Option<&'static str>)>,
    /// The trait impls that format a type.
    pub formats: Vec<(&'static str, FormatTrait)>,
    /// The entries of the program's wiring: the table, the key, and what the key maps to, where the
    /// entry says it.
    pub entries: Vec<(&'static str, &'static str, Option<TestTy>)>,
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasTraitRefType.{TraitRef = TestBound})]
impl TypeWithoutKindFinder {
    fn type_without_kind(&self, bound: TraitRef) -> Option<Ty> {
        (bound.trait_name == "ErrorImplKind").then_some(bound.ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasRaiserType.{open Raiser},
)]
impl RaiserReader {
    fn raiser_of(&self, obligation: TraitRef) -> Option<Raiser> {
        (obligation.trait_name == "ErrorRaiser").then_some(Raiser {
            provider: obligation.ty,
            context: obligation.context,
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TypeWithoutErrorFinder {
    fn type_without_error(
        &self,
        #[implicit] unmet: &Vec<(&'static str, Option<&'static str>)>,
        source: Ty,
    ) -> Option<Ty> {
        let mut unmet = unmet.iter();
        match unmet.find(|(name, _)| source == TestTy::Named(name)) {
            Some((_, inner)) => inner.map(TestTy::Named),
            None => Some(source),
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl FormatChecker {
    fn is_formatted_by(
        &self,
        #[implicit] formats: &Vec<(&'static str, FormatTrait)>,
        source: Ty,
        format: FormatTrait,
    ) -> bool {
        let mut formats = formats.iter();
        formats.any(|&(ty, found)| source == TestTy::Named(ty) && found == format)
    }
}

/// The impl of an entry is its place in the list.
#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = usize},
    HasTyType.{Ty = TestTy},
    HasWiringEntryType.{open WiringEntry},
)]
impl WiringEntryLister {
    fn wiring_entries(
        &self,
        #[implicit] entries: &Vec<(&'static str, &'static str, Option<TestTy>)>,
        table: Ty,
    ) -> Vec<WiringEntry> {
        let entries = entries.iter().enumerate();
        entries
            .map(|(impl_did, &(table, key, _))| WiringEntry {
                impl_did,
                table: TestTy::Named(table),
                key: TestTy::Named(key),
            })
            .filter(|entry| entry.table == table)
            .collect()
    }

    fn local_wiring_entries(&self) -> Vec<WiringEntry> {
        Vec::new()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = usize},
    HasTyType.{Ty = TestTy},
    HasWiringEntryType.{open WiringEntry},
)]
impl RaiserEntryReader {
    fn raiser_delegate(
        &self,
        #[implicit] entries: &Vec<(&'static str, &'static str, Option<TestTy>)>,
        entry: &WiringEntry,
    ) -> Option<Ty> {
        let (_, key, delegate) = entries[entry.impl_did];
        delegate.filter(|_| key == "ErrorRaiserComponent")
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl RedirectReader {
    fn redirect_path(&self, delegate: Ty) -> Option<String> {
        match delegate {
            TestTy::Redirect(path) => path.map(str::to_owned),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl LocalTypeRecognizer {
    fn is_local_type(&self, #[implicit] local: &Vec<&'static str>, ty: Ty) -> bool {
        local.iter().any(|name| ty == TestTy::Named(name))
    }
}

/// The type `ty` as the compiler prints it.
fn print(ty: TestTy) -> String {
    match ty {
        TestTy::Named(name) => name.to_owned(),
        TestTy::List(name) => format!("Cons<{name}, Nil>"),
        TestTy::Redirect(_) => format!("{ty:?}"),
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        print(ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyRenderer {
    fn render_ty(&self, ty: Ty) -> String {
        match ty {
            TestTy::List(name) => format!("Product![{name}]"),
            _ => print(ty),
        }
    }
}

delegate_components! {
    TestFactCx {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.DefIdTypeProviderComponent: UseType<usize>,
        @cargo_cgp.facts.types.TyTypeProviderComponent: UseType<TestTy>,
        @cargo_cgp.facts.types.TraitRefTypeProviderComponent: UseType<TestBound>,
        @cargo_cgp.errors: AnswerFromLists,
        [
            WiringEntryListerComponent,
            RedirectReaderComponent,
            LocalTypeRecognizerComponent,
            TyPrinterComponent,
            TyRendererComponent,
        ]: AnswerFromLists,
    }
}
