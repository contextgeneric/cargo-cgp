//! A context over the shipped leaf, which merges causes and words them as the emitter's do.

use cargo_cgp_cause::LeafTypeProviderComponent;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;

/// The context.
pub struct LeafCx;

delegate_components! {
    LeafCx {
        namespace DefaultNamespace;

        @cargo_cgp.wording: SharedWordings,
        LeafTypeProviderComponent: UseType<Leaf>,
    }
}
