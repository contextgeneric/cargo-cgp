//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BoundedTypeListerComponent, DefIdTypeProviderComponent, ImplHeaderReaderComponent,
    ItemNamerComponent, LocalImplListerComponent, OwnerImplFinderComponent,
    TyTypeProviderComponent, TypeNamerComponent,
};
use cargo_cgp_rustc_handle::{NameItemByDefId, NameTypeByDefinition};
use cargo_cgp_rustc_impls::{
    FindOwnerAmongImpls, ListImplsBySpan, ReadImplClauses, ReadImplTraitRef,
};
pub use cargo_cgp_rustc_testing::trait_named;
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        ItemNamerComponent: NameItemByDefId,
        TypeNamerComponent: NameTypeByDefinition,
        OwnerImplFinderComponent: FindOwnerAmongImpls,
        ImplHeaderReaderComponent: ReadImplTraitRef,
        BoundedTypeListerComponent: ReadImplClauses,
        LocalImplListerComponent: ListImplsBySpan,
    }
}

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the compiler's context, the type that the alias stands for, and the alias itself.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, Ty<'tcx>, DefId) + Send,
) {
    cargo_cgp_rustc_testing::with_subject(items, alias, |tcx, ty, subject| {
        check(ReaderCx { tcx }, ty, subject);
    });
}

/// The impl of the trait named `trait_name` in the program for a type whose text is `for_type`.
pub fn impl_of(cx: ReaderCx<'_>, trait_name: &str, for_type: &str) -> DefId {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, trait_name));
    let found = impls.find(|&impl_did| {
        impl_did.is_local() && cx.tcx.type_of(impl_did).skip_binder().to_string() == for_type
    });
    found.unwrap_or_else(|| panic!("no impl of `{trait_name}` is for `{for_type}`"))
}
