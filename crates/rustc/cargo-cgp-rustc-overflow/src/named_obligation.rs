//! The obligation that the text of an overflow names.

use cargo_cgp_rustc_blanket_traits::is_blanket_trait;
use cargo_cgp_rustc_components::is_consumer_trait;
use cargo_cgp_rustc_handle::trait_name;
use cargo_cgp_rustc_wired_types::wired_types;
use cargo_cgp_signals::{own_name_of_trait, subject_and_trait};
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
use rustc_span::Symbol;
use rustc_span::def_id::DefId;

/// The obligation that `requirement`, the text of an overflow, names: `App: CanGreet`, or the trait
/// of `<App as HasErrorType>::Error == _`. The compiler writes a trait and a type with their
/// modules where two items have one name, so the text tells the items apart.
///
/// Postcondition: the trait and the type of the obligation print as the text has them. `None` when
/// no context with a table, or no consumer or blanket trait without parameters, prints so, or when
/// several do.
///
/// Precondition: the compiler has worked out the shortest paths of its types.
pub fn named_obligation<'tcx>(
    tcx: TyCtxt<'tcx>,
    requirement: &str,
) -> Option<ty::PolyTraitClause<'tcx>> {
    // A trait with arguments prints as no candidate does.
    let (subject, trait_path) = subject_and_trait(requirement)?;
    let trait_did = only(traits_printed_as(tcx, trait_path))?;
    let context = named_context(tcx, subject)?;
    Some(ty::Binder::dummy(ty::TraitRef::new(tcx, trait_did, [context])).upcast(tcx))
}

/// The one type with a table of its own that the compiler prints as `subject`.
///
/// `None` also for a type with the lifetime `'static`. It prints in another way here, since the
/// lifetimes of the types are erased.
pub fn named_context<'tcx>(tcx: TyCtxt<'tcx>, subject: &str) -> Option<Ty<'tcx>> {
    only(wired_types(tcx).filter(|table| table.to_string() == subject))
}

/// The consumer traits and blanket traits without parameters that the compiler prints as `path`.
fn traits_printed_as(tcx: TyCtxt<'_>, path: &str) -> impl Iterator<Item = DefId> {
    let own_name = own_name_of_trait(path).map(Symbol::intern);
    tcx.all_traits_including_private()
        .filter(move |&trait_did| {
            // Most traits have another name, which is the cheapest question.
            Some(tcx.item_name(trait_did)) == own_name
                && tcx.generics_of(trait_did).count() == 1
                && trait_name(tcx, trait_did) == path
                && (is_consumer_trait(tcx, trait_did) || is_blanket_trait(tcx, trait_did))
        })
}

/// The one item of `items`, or `None` when there are none or several.
fn only<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let item = items.next()?;
    items.next().is_none().then_some(item)
}
