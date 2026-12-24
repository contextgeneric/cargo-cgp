//! Wording the recovered conflicting impls into a [`WiringConflict`].

use cargo_cgp_wiring_conflicts::{
    DuplicateRedirect, DuplicateWiring, MultipleNamespaces, RedirectCollision, WiringConflict,
};
use cargo_cgp_wiring_key::WiringKey;
use rustc_middle::ty::TyCtxt;

use crate::detect::conflict::{
    ConflictSide, DelegateImpl, EntryTarget, maps_one_key, overlap_conflict,
};
use crate::resolve::query::{component_params, describe_key};

/// Word the recovered impls into a [`WiringConflict`], picking the shape from how the two entries
/// relate: a redirect when they map one key and one or both map it to a `RedirectLookup`, a plain
/// duplicate, or an overlap of two distinct keys. `None` when a key cannot be rendered to a surface
/// form, when the first entry is not a local impl, or when neither of two distinct keys covers the
/// other.
pub fn build_conflict<'tcx>(
    tcx: TyCtxt<'tcx>,
    conflicting: &DelegateImpl<'tcx>,
    first: Option<&DelegateImpl<'tcx>>,
) -> Option<WiringConflict> {
    let context = tcx
        .erase_and_anonymize_regions(conflicting.self_ty)
        .to_string();
    let conflicting_side = ConflictSide {
        impl_did: conflicting.impl_did,
        key: conflicting.key,
        delegate: conflicting.delegate,
    };
    // Without the first entry the tool cannot say what the key collides with. rustc labels the
    // first impl only when it is local; an upstream one (the blanket forwarding of a namespace the
    // context joins in another crate) appears in a note instead, and calling that a duplicate entry
    // would be false. So the diagnostic keeps rustc's wording, which names the upstream impl.
    let first = first?;
    let first_side = ConflictSide {
        impl_did: first.impl_did,
        key: first.key,
        delegate: first.delegate,
    };
    if maps_one_key(tcx, &first_side, &conflicting_side)
        && let Some(conflict) = redirect_conflict(tcx, &context, &first_side, &conflicting_side)
    {
        return Some(conflict);
    }

    let key = describe_key(tcx, conflicting.key, conflicting.impl_did)?;
    let first_key = describe_key(tcx, first.key, first.impl_did)?;
    match (&first_key, &key) {
        // Two blanket forwardings, each over every key: a context joining more than one
        // namespace (`namespace` desugars to a bare-key `for` loop, so the two are the same shape).
        (WiringKey::Blanket(first_ns), WiringKey::Blanket(second_ns)) => {
            Some(WiringConflict::MultipleNamespaces(MultipleNamespaces {
                context,
                first: first_ns.clone(),
                second: second_ns.clone(),
            }))
        }
        _ if first_key == key => Some(WiringConflict::DuplicateWiring(DuplicateWiring {
            context,
            key,
        })),
        _ => overlap_conflict(
            tcx,
            context,
            (&first_side, first_key),
            (&conflicting_side, key),
        ),
    }
}

/// Recognize a collision over one key in which at least one entry redirects it: both redirecting is
/// a duplicate redirect (naming both targets), one is a redirect collision whose fix names the
/// other entry's provider. The caller asks only for entries that map one key ([`maps_one_key`]). A
/// blanket forwarding (a namespace join, or a namespace's inheritance blanket) redirects when it
/// maps the other entry's concrete key to a `RedirectLookup`, and the message then names that
/// concrete key. `None` when neither entry redirects. `subject` is the context or the namespace the
/// collision is reported on.
pub fn redirect_conflict<'tcx>(
    tcx: TyCtxt<'tcx>,
    subject: &str,
    first: &ConflictSide<'tcx>,
    conflicting: &ConflictSide<'tcx>,
) -> Option<WiringConflict> {
    let first_target = first.target(tcx, conflicting.key);
    let conflicting_target = conflicting.target(tcx, first.key);
    // The key both entries map, as written: the concrete side's when one is a blanket.
    let named = if conflicting.is_blanket() {
        first
    } else {
        conflicting
    };
    let key_ty = named.key;
    let key = || describe_key(tcx, key_ty, named.impl_did);
    let context = subject.to_owned();
    match (first_target, conflicting_target) {
        (EntryTarget::Redirect(first_path), EntryTarget::Redirect(second_path)) => {
            Some(WiringConflict::DuplicateRedirect(DuplicateRedirect {
                context,
                key: key()?,
                first_path,
                second_path,
            }))
        }
        (EntryTarget::Redirect(path), EntryTarget::Provider(provider))
        | (EntryTarget::Provider(provider), EntryTarget::Redirect(path)) => {
            Some(WiringConflict::RedirectCollision(RedirectCollision {
                context,
                key: key()?,
                path,
                provider,
                params: component_params(tcx, key_ty),
            }))
        }
        (EntryTarget::Provider(_), EntryTarget::Provider(_)) => None,
    }
}
