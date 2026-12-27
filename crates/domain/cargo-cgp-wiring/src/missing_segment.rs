//! Deciding the generic key that a near miss without a parameter's segment should be written as.

use cargo_cgp_facts::{
    CanListWiringEntries, CanReadComponentParams, HasTyType, HasWiringEntryType, WiringEntry,
};
use cgp::prelude::*;

use crate::{
    CanListPathSegments, CanRenderPath, KeySegment, KeySegmentFacts, WiredSegment,
    concrete_position, key_segment_fix,
};

/// Comparing a segment of a wired key with one of a missing path.
#[cgp_component(SegmentComparer)]
#[prefix(@cargo_cgp.wiring in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanCompareSegments {
    /// How the segment `wired` of an entry's key compares with the segment `missing` of a path. A
    /// segment that is a type parameter itself is generic, and one that only holds a parameter is
    /// not. Two types that differ in their lifetimes alone are the same.
    fn compare_segments(&self, wired: Ty, missing: Ty) -> WiredSegment;
}

/// The generic key that `similar`, a near miss among the keys of `table` for the path `missing`,
/// should be written as, when it lacks the segment of one of the component's parameters.
///
/// Postcondition: that of [`key_segment_fix()`], over the spelling of `missing`, the parameters of
/// the component that its first segment is the key of, and the [`concrete_position`] of each key of
/// `table` that has as many segments as `missing`. `None` when `missing` is no path or has no
/// spelling.
#[cgp_fn(CanDecideMissingSegment)]
#[uses(
    CanListPathSegments,
    CanRenderPath,
    CanReadComponentParams,
    CanListWiringEntries,
    CanCompareSegments
)]
#[use_type(HasTyType.Ty, HasWiringEntryType.{open WiringEntry})]
pub fn near_miss_segment(&self, table: Ty, missing: Ty, similar: &str) -> Option<KeySegment> {
    let segments = self.path_segments(missing);
    let component = *segments.first()?;
    let concrete_positions = self
        .wiring_entries(table)
        .iter()
        .filter_map(|entry: &WiringEntry| {
            let wired = self.path_segments(entry.key);
            if wired.len() != segments.len() {
                return None;
            }
            let compared: Vec<WiredSegment> = wired
                .iter()
                .zip(&segments)
                .map(|(wired, missing)| self.compare_segments(*wired, *missing))
                .collect();
            concrete_position(&compared)
        })
        .collect();
    key_segment_fix(KeySegmentFacts {
        missing: self.render_path(missing)?,
        similar: similar.to_owned(),
        params: self.component_params(component),
        concrete_positions,
    })
}
