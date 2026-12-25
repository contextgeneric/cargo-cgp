//! What the test context answers where the causes of `cargo-cgp-wiring` ask. The crate's own tests
//! hold those causes, so a program here has no namespace and no registered path.

use cargo_cgp_facts::{
    HasDefIdType, HasTyType, JoinedDelegateReader, JoinedDelegateReaderComponent, KeyDescriber,
    KeyDescriberComponent, NilRecognizer, NilRecognizerComponent, PathSplitter,
    PathSplitterComponent, TyPrinter, TyPrinterComponent, TypeNamer, TypeNamerComponent,
};
use cargo_cgp_wiring::{
    NamespaceJoinReader, NamespaceJoinReaderComponent, PathRenderer, PathRendererComponent,
    RegisteredPathFinder, RegisteredPathFinderComponent, SegmentComparer, SegmentComparerComponent,
    WiredSegment,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::providers::fact_cx::{AnswerFromLists, TestTy, render};

/// The `@`-path that `ty` is.
fn spelled(ty: TestTy) -> Option<String> {
    match ty {
        TestTy::Path(segment) => Some(format!("@{segment}")),
        _ => None,
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl KeyDescriber {
    fn describe_key(&self, key: Ty, _impl_did: DefId) -> Option<WiringKey> {
        Some(match spelled(key) {
            Some(path) => WiringKey::Path(path),
            None => WiringKey::Component(render(key)),
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl PathSplitter {
    fn split_path(&self, ty: Ty) -> Option<(Ty, Ty)> {
        match ty {
            TestTy::Path(segment) => Some((TestTy::Named(segment), TestTy::Named("Nil"))),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl PathRenderer {
    fn render_path(&self, path: Ty) -> Option<String> {
        spelled(path)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SegmentComparer {
    fn compare_segments(&self, wired: Ty, missing: Ty) -> WiredSegment {
        if wired == missing {
            WiredSegment::Same
        } else {
            WiredSegment::Other
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        Some(render(ty))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        render(ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl NilRecognizer {
    fn is_nil(&self, ty: Ty) -> bool {
        ty == TestTy::Named("Nil")
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl NamespaceJoinReader {
    fn joined_namespace(&self, _join_did: DefId, _join_key: Ty) -> Option<DefId> {
        None
    }

    fn is_default_namespace(&self, _namespace: DefId) -> bool {
        false
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl JoinedDelegateReader {
    fn joined_delegate(&self, _join_did: DefId, _join_key: Ty, _key: Ty) -> Option<Ty> {
        None
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl RegisteredPathFinder {
    fn registered_path(&self, _key: Ty) -> Option<String> {
        None
    }
}
