//! What a `UseDyn` component needs where its field's value lacks the generated dyn trait.

use cargo_cgp_bounds::BoundHint;
use cargo_cgp_item_names::{AS_DYN_TYPE, CGP_COMPONENT_CRATE, USE_DYN_TYPE};
use rustc_middle::ty::print::PrintTraitRefExt as _;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::data::{partial_value, read_partial};
use crate::resolve::label::fold_empty_lists;
use crate::resolve::query::{consumer_of_provider, decode_symbol, is_cgp_item};

/// The hint for the ordinary bound `leaf_ref` that the impl of `parent`, a provider-trait
/// obligation on `UseDyn<Tag>`, puts on the value its field holds, or `None` for any other bound.
///
/// The bound's trait is the one that `#[derive_dyn]` generates, recognized by its impl for
/// `AsDyn`. The impl's other bounds, such as the field value's `Deref`, get no hint, since the
/// field's trait object is not their trait. The context is the provider trait's first type
/// argument after the provider. On a partial value, the hint says that dyn providers are not
/// supported there, since the field's trait object is over the struct rather than its builder.
/// Otherwise it names the field and the generated trait the field must hold.
pub fn dyn_bound_hint<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Option<BoundHint> {
    let parent = parent?;
    let ty::Adt(provider, provider_args) = parent.self_ty().kind() else {
        return None;
    };
    if !is_cgp_item(tcx, provider.did(), USE_DYN_TYPE, CGP_COMPONENT_CRATE)
        || !is_generated_dyn_trait(tcx, leaf_ref.def_id)
    {
        return None;
    }
    let context = parent.args.types().nth(1)?;
    if let Some(partial) = read_partial(tcx, context) {
        return Some(BoundHint::DynOnPartial {
            context: partial_value(&partial),
        });
    }
    let field = decode_symbol(tcx, provider_args.type_at(0))?;
    let consumer = consumer_of_provider(tcx, parent.def_id, None)?;
    Some(BoundHint::DynField {
        field,
        dyn_trait: fold_empty_lists(tcx, leaf_ref)
            .print_only_trait_path()
            .to_string(),
        consumer: tcx.item_name(consumer).to_string(),
    })
}

/// Whether `def_id` is a trait `#[derive_dyn]` generates: one with an impl for `cgp-component`'s
/// `AsDyn<P>`, the value form of every provider.
fn is_generated_dyn_trait(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    tcx.is_trait(def_id)
        && tcx.all_impls(def_id).any(|impl_did| {
            match tcx.impl_trait_ref(impl_did).skip_binder().self_ty().kind() {
                ty::Adt(def, _) => is_cgp_item(tcx, def.did(), AS_DYN_TYPE, CGP_COMPONENT_CRATE),
                _ => false,
            }
        })
}
