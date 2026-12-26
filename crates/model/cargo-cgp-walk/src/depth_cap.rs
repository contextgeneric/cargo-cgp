//! How deep the walk descends before it gives up.

use cgp::prelude::*;

/// Bound on how deep the dependency-graph walk descends before giving up, so a pathological or
/// cyclic wiring cannot make it loop. Each logical wiring hop expands to several walk frames: a
/// consumer obligation, the delegation-routing provider obligation, a `RedirectLookup`, the real
/// provider obligation, then the next consumer, so a deeply nested data type (e.g. a
/// `Vec<Vec<record>>` threaded through iterator/deref/record providers) reaches its root cause only
/// tens of frames down. The bound is set well above that so a genuine chain resolves rather than
/// declining to the raw fallback, but not so high that a *divergent* wiring grinds through the
/// trait solver at every frame for a long time before giving up. A divergent wiring's obligations
/// keep growing without ever exactly repeating, so the cycle guard cannot catch it.
///
/// It is the last of the guards, and bounds the depth alone. A lookup on which the compiler gives
/// up too is cut long before ([`grows_without_end`](crate::CanFollowGrowth::grows_without_end)),
/// and one that grows in two branches goes through no loop a third time
/// ([`KnownLoops`](crate::KnownLoops)).
pub const MAX_DEPTH: u32 = 256;

/// Limiting how deep the walk goes.
#[cgp_component(DepthCapGetter)]
pub trait HasDepthCap {
    /// The depth of the deepest node that the walk enters. The node that it starts at has the depth
    /// zero, and each requirement below a node is one deeper.
    fn depth_cap(&self) -> u32;
}

/// Limits the walk to [`MAX_DEPTH`].
#[cgp_impl(new UseMaxDepth)]
impl DepthCapGetter {
    fn depth_cap(&self) -> u32 {
        MAX_DEPTH
    }
}
