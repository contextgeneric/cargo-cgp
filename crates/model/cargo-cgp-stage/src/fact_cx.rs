//! The context over which a stage's decision asks the compiler about the program.

use cgp::prelude::*;

/// Building the context that answers the facts of a stage's decision. The emitter's context
/// outlives the compiler handle, so it cannot answer them itself.
#[cgp_component(FactCxBuilder)]
pub trait HasFactCx<'a, Handle> {
    /// The fact context, over the handle and what this context lends it.
    type FactCx;

    /// The fact context for one diagnostic. A fact may query the compiler, so a stage builds the
    /// context only after its gate admits the diagnostic, as
    /// [`run_stage`](crate::CanRunStage::run_stage) requires.
    fn fact_cx(&'a self, handle: Handle) -> Self::FactCx;
}
