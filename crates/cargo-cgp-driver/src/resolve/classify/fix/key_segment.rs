//! Reading the facts of a near miss that lacks a segment for one of its component's parameters.

use cargo_cgp_error_processing::{KeySegment, KeySegmentFacts, key_segment_fix};
use rustc_middle::ty::{self, Ty, TyCtxt};

use crate::config::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use crate::resolve::query::{component_params, find_cgp_trait, path_cons_parts, render_path};

/// The generic key that `similar`, the near miss of the redirect path `missing` that `context`
/// wires, should be written as, when it lacks a segment for one of the component's parameters.
/// [`key_segment_fix`] decides it over the facts read here.
pub fn near_miss_segment<'tcx>(
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
    missing: Ty<'tcx>,
    similar: &str,
) -> Option<KeySegment> {
    let segments = path_segments(tcx, missing)?;
    let component = *segments.first()?;
    key_segment_fix(KeySegmentFacts {
        missing: render_path(tcx, missing)?,
        similar: similar.to_owned(),
        params: component_params(tcx, component),
        concrete_positions: concrete_positions(tcx, context, &segments),
    })
}

/// The segment positions at which `context` wires a key that matches the `missing` segments at
/// every other position, a generic segment matching any type, with a concrete type there.
fn concrete_positions<'tcx>(
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
    missing: &[Ty<'tcx>],
) -> Vec<usize> {
    let (ty::Adt(context_def, _), Some(delegate_component)) = (
        context.kind(),
        find_cgp_trait(tcx, DELEGATE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE),
    ) else {
        return Vec::new();
    };
    let mut positions: Vec<usize> = tcx
        .all_impls(delegate_component)
        .filter_map(|impl_did| {
            let trait_ref = tcx
                .impl_trait_ref(impl_did)
                .instantiate_identity()
                .skip_norm_wip();
            match trait_ref.self_ty().kind() {
                ty::Adt(def, _) if def.did() == context_def.did() => {}
                _ => return None,
            }
            let wired = path_segments(tcx, trait_ref.args.type_at(1))?;
            if wired.len() != missing.len() {
                return None;
            }
            let differing: Vec<usize> = (0..wired.len())
                .filter(|&at| {
                    !matches!(wired[at].kind(), ty::Param(_))
                        && tcx.erase_and_anonymize_regions(wired[at])
                            != tcx.erase_and_anonymize_regions(missing[at])
                })
                .collect();
            match differing.as_slice() {
                [at] => Some(*at),
                _ => None,
            }
        })
        .collect();
    positions.sort_unstable();
    positions.dedup();
    positions
}

/// The segment types of a `PathCons` path, without the generic tail that `cgp`'s macros end a key
/// with. `None` for a type that is no path.
fn path_segments<'tcx>(tcx: TyCtxt<'tcx>, path: Ty<'tcx>) -> Option<Vec<Ty<'tcx>>> {
    let mut segments = Vec::new();
    let mut rest = path;
    while let Some((segment, tail)) = path_cons_parts(tcx, rest) {
        segments.push(segment);
        rest = tail;
    }
    (!segments.is_empty()).then_some(segments)
}
