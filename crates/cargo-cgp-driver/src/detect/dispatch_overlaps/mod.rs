//! The decision on an overlap with a dispatched trait, and what it asks of the compiler.

mod auto_dispatch_overlap_decision;
mod walk_facts;

pub use auto_dispatch_overlap_decision::*;
pub use walk_facts::*;
