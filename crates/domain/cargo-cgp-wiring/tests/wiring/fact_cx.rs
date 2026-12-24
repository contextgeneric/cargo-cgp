//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_facts::{
    ComponentParamsReader, ComponentParamsReaderComponent, DefIdTypeProviderComponent,
    HasDefIdType, HasTyType, HasWiringEntryType, KeyDescriber, KeyDescriberComponent, PathSplitter,
    PathSplitterComponent, TyTypeProviderComponent, WiringEntry, WiringEntryLister,
    WiringEntryListerComponent,
};
use cargo_cgp_wiring::{
    PathRenderer, PathRendererComponent, SegmentComparer, SegmentComparerComponent, WiredSegment,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A struct, by its name. One whose name ends in `Component` is a component's key.
    Named(&'static str),
    /// A type parameter. As a key, it stands for every key.
    Param(&'static str),
    /// A path of the segments.
    Path(&'static [TestTy]),
}

/// A segment without a spelling, so a path with it has none either.
pub const UNSPELLED: TestTy = TestTy::Named("?");

/// The `@`-path of `segments`, or `None` when one of them has no spelling.
pub fn spell_path(segments: &[TestTy]) -> Option<String> {
    let names: Vec<&str> = segments
        .iter()
        .map(|segment| match *segment {
            UNSPELLED | TestTy::Path(_) => None,
            TestTy::Named(name) | TestTy::Param(name) => Some(name),
        })
        .collect::<Option<_>>()?;
    Some(format!("@{}", names.join(".")))
}

/// A program with `entries` as its wiring. The impl of an entry for every key is named after the
/// trait that bounds the key, and the impl of any other entry is `entry`.
#[derive(Clone, HasField)]
pub struct TestFactCx {
    pub entries: Vec<WiringEntry<TestFactCx>>,
}

/// The component of the tests that takes parameters, `Style` and `Shape`.
pub const DRAWER: TestTy = TestTy::Named("DrawerComponent");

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
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl KeyDescriber {
    fn describe_key(&self, key: Ty, impl_did: DefId) -> Option<WiringKey> {
        Some(match key {
            TestTy::Param(_) => WiringKey::Blanket(impl_did.to_owned()),
            TestTy::Path(segments) => WiringKey::Path(spell_path(segments)?),
            TestTy::Named(name) if name.ends_with("Component") => {
                WiringKey::Component(name.to_owned())
            }
            TestTy::Named(name) => WiringKey::Type(name.to_owned()),
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl PathSplitter {
    fn split_path(&self, ty: Ty) -> Option<(Ty, Ty)> {
        match ty {
            TestTy::Path([first, rest @ ..]) => Some((*first, TestTy::Path(rest))),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl PathRenderer {
    fn render_path(&self, path: Ty) -> Option<String> {
        match path {
            TestTy::Path(segments) => spell_path(segments),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl ComponentParamsReader {
    fn component_params(&self, key: Ty) -> Vec<String> {
        if key == DRAWER {
            vec!["Style".to_owned(), "Shape".to_owned()]
        } else {
            Vec::new()
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SegmentComparer {
    fn compare_segments(&self, wired: Ty, missing: Ty) -> WiredSegment {
        match wired {
            TestTy::Param(_) => WiredSegment::Generic,
            _ if wired == missing => WiredSegment::Same,
            _ => WiredSegment::Other,
        }
    }
}

delegate_components! {
    TestFactCx {
        DefIdTypeProviderComponent: UseType<&'static str>,
        TyTypeProviderComponent: UseType<TestTy>,
        [
            WiringEntryListerComponent,
            KeyDescriberComponent,
            PathSplitterComponent,
            PathRendererComponent,
            ComponentParamsReaderComponent,
            SegmentComparerComponent,
        ]: AnswerFromLists,
    }
}

/// The table that the tests ask about.
pub const APP: TestTy = TestTy::Named("App");
/// Another table of the program.
pub const OTHER: TestTy = TestTy::Named("Other");

/// The entry of `table` for `key`.
pub fn entry(table: TestTy, key: TestTy) -> WiringEntry<TestFactCx> {
    blanket_entry(table, key, "entry")
}

/// The entry of `table` for `key`, whose impl `trait_name` names, as it does where `key` stands for
/// every key.
pub fn blanket_entry(
    table: TestTy,
    key: TestTy,
    trait_name: &'static str,
) -> WiringEntry<TestFactCx> {
    WiringEntry::<TestFactCx> {
        impl_did: trait_name,
        table,
        key,
    }
}
