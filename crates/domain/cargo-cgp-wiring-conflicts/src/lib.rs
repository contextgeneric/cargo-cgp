#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod orphan;
mod signals;
mod wiring_conflict;

pub use code::{
    DUPLICATE_REDIRECT, DUPLICATE_WIRING, MULTIPLE_NAMESPACES, ORPHAN_FOREIGN_NAMESPACE,
    OVERLAPPING_WIRING, REDIRECT_COLLISION,
};
pub use orphan::{
    OrphanConflict, OrphanTrigger, PlanOrphanConflict, orphan_conflict_help, plan_orphan_conflict,
};
pub use signals::mentions_orphan_param_text;
pub use wiring_conflict::{
    DuplicateRedirect, DuplicateWiring, MultipleNamespaces, OverlappingWiring,
    PlanDuplicateRedirect, PlanDuplicateWiring, PlanMultipleNamespaces, PlanOverlappingWiring,
    PlanRedirectCollision, RedirectCollision, WiringConflict, plan_duplicate_redirect,
    plan_duplicate_wiring, plan_multiple_namespaces, plan_overlapping_wiring,
    plan_redirect_collision, redirect_collision_help,
};
