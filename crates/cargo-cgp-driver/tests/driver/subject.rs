//! The type that a source names, for the tests of the facts that the compiler's context answers.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::RustcCache;
pub use cargo_cgp_rustc_testing::trait_named;
use rustc_middle::ty::Ty;
use rustc_span::def_id::DefId;

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the compiler's context, the type that the alias stands for, and the alias itself.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'a, 'tcx> FnOnce(RustcCx<'a, 'tcx>, Ty<'tcx>, DefId) + Send,
) {
    cargo_cgp_rustc_testing::with_subject(items, alias, |tcx, ty, subject| {
        let cache = RustcCache::default();
        check(RustcCx { tcx, cache: &cache }, ty, subject);
    });
}
