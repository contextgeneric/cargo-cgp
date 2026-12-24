//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, HasDefIdType, HasObligationType, HasTyType, HasWiringEntryType,
    ObligationTypeProviderComponent, TyRenderer, TyRendererComponent, TyTypeProviderComponent,
    WiringEntry, WiringEntryLister, WiringEntryListerComponent,
};
use cargo_cgp_providers::{
    KeyMatcher, KeyMatcherComponent, ProviderForImplFinder, ProviderForImplFinderComponent,
    ProviderRequirementReader, ProviderRequirementReaderComponent, WrittenDelegateReader,
    WrittenDelegateReaderComponent,
};
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A struct, by its name.
    Named(&'static str),
    /// A type parameter. As a key, it stands for every key.
    Param,
}

/// A requirement that a test's program does not meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestRequirement {
    /// `IsProviderFor` on the type, for the component.
    ProviderFor(TestTy, TestTy),
    /// A requirement of another trait.
    Ordinary,
}

/// The impl of an entry that a macro wrote. Any other is named after the provider that it maps its
/// key to, and the program wrote it.
pub const MACRO: &str = "macro";

/// A program, as lists.
#[derive(Default, HasField)]
pub struct TestFactCx {
    /// The entries of the wiring tables.
    pub entries: Vec<WiringEntry<TestFactCx>>,
    /// The impls of `IsProviderFor`, each with its type and its key.
    pub provider_for: Vec<(TestTy, TestTy)>,
}

/// The type `ty` as a message names it.
fn render(ty: TestTy) -> String {
    match ty {
        TestTy::Named(name) => name.to_owned(),
        TestTy::Param => "T".to_owned(),
    }
}

/// Whether an impl for `key` covers `component`.
fn covers(key: TestTy, component: TestTy) -> bool {
    key == component || key == TestTy::Param
}

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasWiringEntryType.{open WiringEntry})]
impl WiringEntryLister {
    fn wiring_entries(
        &self,
        #[implicit] entries: &Vec<WiringEntry>,
        table: Ty,
    ) -> Vec<WiringEntry> {
        entries
            .iter()
            .filter(|entry| entry.table == table)
            .cloned()
            .collect()
    }

    fn local_wiring_entries(&self, #[implicit] entries: &Vec<WiringEntry>) -> Vec<WiringEntry> {
        entries.clone()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyRenderer {
    fn render_ty(&self, ty: Ty) -> String {
        render(ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasObligationType.{Obligation = TestRequirement}, HasTyType.{Ty = TestTy})]
impl ProviderRequirementReader {
    fn provider_requirement(&self, requirement: Obligation) -> Option<(Ty, Ty)> {
        match requirement {
            TestRequirement::ProviderFor(owner, component) => Some((owner, component)),
            TestRequirement::Ordinary => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ProviderForImplFinder {
    fn has_provider_for_impl(
        &self,
        #[implicit] provider_for: &Vec<(TestTy, TestTy)>,
        table: Ty,
        component: Ty,
    ) -> bool {
        provider_for
            .iter()
            .any(|&(ty, key)| ty == table && covers(key, component))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl KeyMatcher {
    fn key_covers(&self, key: Ty, component: Ty) -> bool {
        covers(key, component)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl WrittenDelegateReader {
    fn written_delegate(&self, impl_did: DefId) -> Option<Ty> {
        (impl_did != MACRO).then_some(TestTy::Named(impl_did))
    }
}

delegate_components! {
    TestFactCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<TestTy>,
        ObligationTypeProviderComponent: UseType<TestRequirement>,
        [
            WiringEntryListerComponent,
            TyRendererComponent,
            ProviderRequirementReaderComponent,
            ProviderForImplFinderComponent,
            KeyMatcherComponent,
            WrittenDelegateReaderComponent,
        ]: AnswerFromLists,
    }
}

/// The context that the tests ask about.
pub const APP: TestTy = TestTy::Named("App");

/// The entry of `App` for `key`, whose impl is `impl_did`.
pub fn entry(key: TestTy, impl_did: &'static str) -> WiringEntry<TestFactCx> {
    WiringEntry::<TestFactCx> {
        impl_did,
        table: APP,
        key,
    }
}
