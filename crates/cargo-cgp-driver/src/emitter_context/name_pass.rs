//! The context of the pass over the name-resolution errors.
//!
//! The session owns the emitter's context, and the pass reaches only the diagnostics that its
//! output buffered ([`with_registered_buffer`](crate::emitter::with_registered_buffer)). So the
//! pass words them through a context of its own, with the same planners as the emitter's contexts.

use cargo_cgp_error_processing::SharedWordings;
use cargo_cgp_plan::ClassPlannerComponent;
use cargo_cgp_wiring_names::UnresolvedWiringName;
use cgp::prelude::*;

/// Words the names that do not resolve as the emitter's contexts word their classes.
pub struct NamePassCx;

delegate_components! {
    NamePassCx {
        ClassPlannerComponent: SharedWordings,
    }
}

check_components! {
    NamePassCx {
        ClassPlannerComponent: UnresolvedWiringName,
    }
}
