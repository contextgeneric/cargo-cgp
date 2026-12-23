//! The context of the pass over the name-resolution errors, which runs before any emitter's context
//! transforms a diagnostic.

use cargo_cgp_error_processing::{ClassPlannerComponent, SharedWordings, UnresolvedWiringName};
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
