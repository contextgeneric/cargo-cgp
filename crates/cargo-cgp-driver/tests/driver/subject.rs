//! The type that a source names, for the tests of the facts that the compiler's context answers.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::ResolveCache;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the compiler's context, the type that the alias stands for, and the alias itself.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'a, 'tcx> FnOnce(RustcCx<'a, 'tcx>, Ty<'tcx>, DefId) + Send,
) {
    let source = format!("use cgp::prelude::*;\n{items}\npub type {alias};\n");
    with_tcx(&source, |tcx| {
        let subject = tcx
            .hir_free_items()
            .map(|item| item.owner_id.to_def_id())
            .find(|&item| {
                tcx.def_kind(item) == DefKind::TyAlias && tcx.item_name(item).as_str() == "Subject"
            })
            .expect("the source declares the alias `Subject`");
        let ty = tcx.type_of(subject).instantiate_identity().skip_norm_wip();
        let cache = ResolveCache::default();
        check(RustcCx { tcx, cache: &cache }, ty, subject);
    });
}

/// The one trait named `name` that a source defines or can reach.
pub fn trait_named(tcx: TyCtxt<'_>, name: &str) -> DefId {
    let mut found = tcx
        .all_traits_including_private()
        .filter(|&trait_did| tcx.item_name(trait_did).as_str() == name);
    let trait_did = found
        .next()
        .unwrap_or_else(|| panic!("no trait is named `{name}`"));
    assert_eq!(found.next(), None, "one trait is named `{name}`");
    trait_did
}
