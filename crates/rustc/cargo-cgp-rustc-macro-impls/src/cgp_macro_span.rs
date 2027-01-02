//! Telling what a macro of CGP wrote, by the macro's definition.

use cargo_cgp_item_names::CGP_MACRO_CRATE;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

/// Whether `span` comes from the expansion of a macro of CGP's proc-macro crate whose name
/// `is_name` accepts. Reading the macro's definition holds under a renaming import, and rejects a
/// program's own macro of the same name.
///
/// Precondition: name resolution is over, since the answer comes from a query.
pub fn is_from_macro_of_cgp(tcx: TyCtxt<'_>, span: Span, is_name: impl Fn(&str) -> bool) -> bool {
    span.macro_backtrace().any(|expansion| {
        expansion.macro_def_id.is_some_and(|macro_did| {
            tcx.crate_name(macro_did.krate).as_str() == CGP_MACRO_CRATE
                && is_name(tcx.item_name(macro_did).as_str())
        })
    })
}
