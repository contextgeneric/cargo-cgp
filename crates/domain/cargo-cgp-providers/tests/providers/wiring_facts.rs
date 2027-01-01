//! What the test context answers where the causes of `cargo-cgp-wiring` ask. The crate's own tests
//! hold those causes, so a program here has no namespace, no registered path, and no abstract type.

use cargo_cgp_facts::{
    BoundType, BoundTypeFinder, BoundTypeFinderComponent, HasBoundTypeType, HasDefIdType,
    HasTyType, ItemNamer, ItemNamerComponent, KeyDescriber, KeyDescriberComponent, NilRecognizer,
    NilRecognizerComponent, PathSplitter, PathSplitterComponent, SymbolDecoder,
    SymbolDecoderComponent, TyPrinter, TyPrinterComponent, TypeNamer, TypeNamerComponent,
};
use cargo_cgp_wiring::{
    PathRenderer, PathRendererComponent, RegisteredPathFinder, RegisteredPathFinderComponent,
    ShortNamePlace, ShortNamePlacer, ShortNamePlacerComponent,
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
#[use_type(HasTyType.{Ty = TestTy})]
impl RegisteredPathFinder {
    fn registered_path(&self, _key: Ty) -> Option<String> {
        None
    }

    fn is_registered(&self, _key: Ty) -> bool {
        false
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasBoundTypeType.{open BoundType})]
impl BoundTypeFinder {
    fn bound_type(
        &self,
        #[implicit] bound_types: &Vec<(TestTy, BoundType)>,
        key: Ty,
    ) -> Option<BoundType> {
        let mut bound_types = bound_types.iter();
        bound_types
            .find(|(known, _)| *known == key)
            .map(|(_, bound)| bound.clone())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SymbolDecoder {
    fn decode_symbol(&self, _ty: Ty) -> Option<String> {
        None
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        item.to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl ShortNamePlacer {
    fn short_name_place(
        &self,
        #[implicit] short_name_place: &Option<ShortNamePlace>,
        _short_name: DefId,
        _table: Ty,
    ) -> ShortNamePlace {
        short_name_place
            .clone()
            .unwrap_or(ShortNamePlace::OutOfReach)
    }
}
