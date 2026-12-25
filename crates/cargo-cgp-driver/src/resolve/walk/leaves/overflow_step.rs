//! Naming why a walk was cut: the provider step and the lookup that grows.

use cargo_cgp_facts::{
    CanPrintTy as _, CanReadBoundParts as _, CanReadComponentKey as _, CanReadProviderContext as _,
    CanReadTraitRef as _,
};
use cargo_cgp_walk::{CanRecognizeRedirectLookup as _, CanRenderTrait as _};
use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};
use rustc_middle::ty;

use crate::resolve::ctx::RustcCx;
use crate::resolve::walk::asked_parts;

/// The provider step `parent` that requires `required`, when `parent` is the provider-trait
/// obligation of a provider a wiring entry chose (not the context's delegation routing, whose
/// `Self` is the context). `grandparent` is the obligation above `parent`: the entry's routing, on
/// the context for a direct entry or on a `RedirectLookup` for an `open` or namespace entry. A
/// provider a higher-order provider holds inside it, such as a dispatcher's inner `UseContext`, is
/// below another provider instead, and no entry names it. The context is the provider trait's own
/// context argument, since `required` can be on another type: a lookup that grows in the type the
/// consumer trait is required of.
pub fn provider_step<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    grandparent: Option<ty::PolyTraitClause<'tcx>>,
    parent: ty::TraitRef<'tcx>,
    required: ty::PolyTraitClause<'tcx>,
) -> Option<OverflowStep> {
    let provider = cx.bound_parts(parent);
    cx.component_key_of(provider.trait_did)?;
    let context = cx.provider_context(parent)?;
    if provider.owner == context {
        return None;
    }
    let routing = asked_parts(cx, grandparent?);
    let chosen_by_entry = routing.trait_did == provider.trait_did
        && (routing.owner == context || cx.is_redirect_lookup(routing.owner));
    if !chosen_by_entry {
        return None;
    }
    Some(OverflowStep {
        provider: cx.print_ty(provider.owner),
        provider_trait: cx.render_trait(parent, 2),
        context: cx.print_ty(context),
        requires: cx.render_trait(cx.trait_ref_of(required), 1),
        required_of: cx.print_ty(asked_parts(cx, required).owner),
    })
}

/// The growing lookup a depth cut ends: the first obligation in `prefix` that a later one repeats
/// for the same trait with other arguments, its `Self` type included, the later one being the first
/// larger requirement, and the provider step just above it. The requirement is named by its trait
/// and arguments when it grows in its arguments (`CanShow<Vec<u32>>`), and by its `Self` type when
/// the `Self` type grows (`Vec<u32>`).
pub fn growing_lookup<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    prefix: &[ty::PolyTraitClause<'tcx>],
) -> WiringOverflow {
    let trait_of = |at: &ty::PolyTraitClause<'tcx>| asked_parts(cx, *at).trait_did;
    let larger = prefix.iter().enumerate().find_map(|(at, first)| {
        prefix[at + 1..]
            .iter()
            .position(|later| trait_of(later) == trait_of(first) && later != first)
            .map(|offset| (at, at + 1 + offset))
    });
    let Some((first, larger)) = larger else {
        return WiringOverflow::Growing {
            larger: None,
            growing: None,
        };
    };
    let larger_on = asked_parts(cx, prefix[larger]).owner;
    let grows_in_self = larger_on != asked_parts(cx, prefix[first]).owner;
    WiringOverflow::Growing {
        larger: Some(if grows_in_self {
            cx.print_ty(larger_on)
        } else {
            cx.render_trait(cx.trait_ref_of(prefix[larger]), 1)
        }),
        growing: prefix[..larger].split_last().and_then(|(parent, above)| {
            provider_step(
                cx,
                above.last().copied(),
                cx.trait_ref_of(*parent),
                prefix[larger],
            )
        }),
    }
}
