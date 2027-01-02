//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{ByteRangeReaderComponent, ImplHeaderReaderComponent, ItemNamerComponent};
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadRangeOfSpan, RustcFactTypes};
use cargo_cgp_rustc_impls::ReadImplTraitRef;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_testing::{with_expanded_tcx, with_tcx};
use cargo_cgp_rustc_undeclared_requirements::UndeclaredRequirementReaders;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types: RustcFactTypes<'tcx>,
        @cargo_cgp.undeclared_requirements: UndeclaredRequirementReaders,
        ByteRangeReaderComponent: ReadRangeOfSpan,
        ImplHeaderReaderComponent: ReadImplTraitRef,
        ItemNamerComponent: NameItemByDefId,
    }
}

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}

/// Run `check` as [`with_items`] does, over `items` that hold a name that does not resolve.
pub fn with_unresolved_items(
    items: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send,
) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_expanded_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
