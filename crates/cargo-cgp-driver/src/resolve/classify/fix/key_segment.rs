//! Reading the facts of a near miss that lacks a segment for one of its component's parameters.

use cargo_cgp_error_processing::{
    KeySegment, KeySegmentFacts, WiredSegment, concrete_position, key_segment_fix,
};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use rustc_middle::ty::{self, Ty, TyCtxt};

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

/// The segment positions at which `context` wires a key of the `missing` path's length that
/// [`concrete_position`] finds keying the path's other segments under a concrete type of its own.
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
            let compared: Vec<WiredSegment> = wired
                .iter()
                .zip(missing)
                .map(|(wired, missing)| {
                    if matches!(wired.kind(), ty::Param(_)) {
                        WiredSegment::Generic
                    } else if tcx.erase_and_anonymize_regions(*wired)
                        == tcx.erase_and_anonymize_regions(*missing)
                    {
                        WiredSegment::Same
                    } else {
                        WiredSegment::Other
                    }
                })
                .collect();
            concrete_position(&compared)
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
