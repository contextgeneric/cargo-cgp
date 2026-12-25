//! The definition that a program gives a path.

use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;

/// The one definition of the program whose path is `path`, without the program's own name, such as
/// `shop::Greeter`.
///
/// # Panics
///
/// Panics when no definition has the path, or several have.
pub fn definition_of(tcx: TyCtxt<'_>, path: &str) -> DefId {
    let whole = format!("::{path}");
    // An item without a name, such as an impl, has a number in its path.
    let mut found = tcx
        .hir_crate_items(())
        .definitions()
        .map(|local| local.to_def_id())
        .filter(|&item| tcx.opt_item_name(item).is_some())
        .filter(|&item| tcx.def_path(item).to_string_no_crate_verbose() == whole);
    let item = found
        .next()
        .unwrap_or_else(|| panic!("no item is `{path}`"));
    assert_eq!(found.next(), None, "one item is `{path}`");
    item
}
