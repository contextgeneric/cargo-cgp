//! Descending the failing obligation to every terminal root-cause leaf.
//!
//! [`entry`] holds the walk's entry points and the fold of the root node's sub-result, [`node`]
//! resolves one node with the cycle guard, the depth cap, and the cache, [`children`] chooses what
//! it descends into, [`missing_wiring`] reads the unmet lookups on the context's own wiring,
//! [`results`] builds the sub-result of a node that ends a path, [`dispatch_step`] names the
//! variant that a dispatch walk tries, and [`overflow_step`] names why a cut walk never resolves.
//! These ask the compiler only through the facts of their context. [`open_lookup`] is the reader of
//! one of these facts.

mod children;
mod dispatch_step;
mod entry;
mod missing_wiring;
mod node;
mod open_lookup;
mod overflow_step;
mod results;

pub use children::*;
pub use dispatch_step::*;
pub use entry::*;
pub use missing_wiring::*;
pub use node::*;
pub use open_lookup::*;
pub use overflow_step::*;
pub use results::*;
