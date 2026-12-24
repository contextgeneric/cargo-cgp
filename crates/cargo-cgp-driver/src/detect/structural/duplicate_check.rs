//! A check table that checks one entry twice.

use cargo_cgp_check_tables::{CheckForm, DuplicateCheck};
use cargo_cgp_claim::Claim;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect::check_macro_at;
use crate::resolve::query::{can_use_component_supertrait, local_trait_impls, same_range};

/// The duplicate check entry an `E0119` at `primary_span` is about: a local impl of a check trait
/// (one whose supertrait is `CanUseComponent`) whose def-span is the caret, which rustc aims at the
/// conflicting impl. The two impls a repeated entry generates are identical, so the entry is read
/// off the one at the caret, and the macro that wrote it says whether the wiring repeats too. An
/// entry of a `delegate_and_check_components!` table also wires its key twice, which the
/// wiring-conflict stage reports as `[CGP-E010]`, so its check impls' conflict restates that
/// mistake and is a `Claim::Drop`. `None` when no check impl is there.
pub fn detect_duplicate_check(
    tcx: TyCtxt<'_>,
    primary_span: Span,
) -> Option<Claim<DuplicateCheck>> {
    for local in local_trait_impls(tcx) {
        let impl_did = local.to_def_id();
        if !same_range(tcx.def_span(impl_did), primary_span) {
            continue;
        }
        let trait_ref = tcx
            .impl_trait_ref(impl_did)
            .instantiate_identity()
            .skip_norm_wip();
        if can_use_component_supertrait(tcx, trait_ref.def_id).is_none() {
            continue;
        }
        if check_macro_at(tcx.def_span(impl_did)) == Some(CheckForm::DelegateAndCheckComponents) {
            return Some(Claim::Drop);
        }
        // A check trait is `__Check{Context}<__Component__, __Params__>`, so its arguments are
        // `[Context, Component, Params]`; a component without parameters is checked at `()`.
        let marker = trait_ref.args.type_at(1);
        let params = trait_ref.args.type_at(2);
        let entry = if params.is_unit() {
            marker.to_string()
        } else {
            format!("{marker}: {params}")
        };
        return Some(Claim::Take(DuplicateCheck {
            context: trait_ref.self_ty().to_string(),
            entry,
        }));
    }
    None
}
