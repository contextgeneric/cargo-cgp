//! The type that a source names, and the traits and requirements of its program.

use rustc_hir::def::DefKind;
use rustc_middle::ty::{self, GenericArg, GenericArgs, Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::with_tcx;

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the `TyCtxt`, the type that the alias stands for, and the alias itself. The source
/// imports the prelude of `cgp`.
///
/// Postcondition: when the call returns, `check` has run once, to its end.
///
/// # Panics
///
/// Panics when the source does not compile or `alias` has another name, as [`with_tcx`] does.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'tcx> FnOnce(TyCtxt<'tcx>, Ty<'tcx>, DefId) + Send,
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
        check(tcx, ty, subject);
    });
}

/// The one trait named `name` that a source defines or can reach.
///
/// # Panics
///
/// Panics when no trait has the name, or several have.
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

/// The trait reference of the trait `name` over `types`, the type that implements it first, with
/// every lifetime of the trait erased.
///
/// # Panics
///
/// Panics when the trait takes more or fewer types than `types` has.
pub fn bound_on<'tcx>(
    tcx: TyCtxt<'tcx>,
    name: &str,
    types: impl IntoIterator<Item = Ty<'tcx>>,
) -> ty::TraitRef<'tcx> {
    let trait_did = trait_named(tcx, name);
    let mut types = types.into_iter();
    let args = GenericArgs::for_item(tcx, trait_did, |param, _| -> GenericArg<'tcx> {
        match param.kind {
            ty::GenericParamDefKind::Lifetime => tcx.lifetimes.re_erased.into(),
            _ => types.next().expect("a type for each parameter").into(),
        }
    });
    assert_eq!(types.next(), None, "`{name}` takes no more types");
    ty::TraitRef::new_from_args(tcx, trait_did, args)
}
