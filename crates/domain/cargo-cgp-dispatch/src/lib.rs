#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod describe;
mod dispatch_owner;
mod fix;
mod groups;
mod help;
mod leaves;
mod reconcile;
mod step;

pub use code::DEP_PAYLOAD_WITHOUT_TRAIT;
pub use describe::{DescribeFieldlessVariant, DescribePayloadWithoutTrait};
pub use dispatch_owner::{
    DispatchMismatchFacts, DispatchMismatchShape, WiringHop, WiringHopFacts,
    dispatch_mismatch_shape, wiring_hop,
};
pub use fix::PayloadFix;
pub use help::{HelpFieldlessVariant, HelpPayloadWithoutTrait};
pub use leaves::{DispatchLeaf, FieldlessVariant, PayloadWithoutTrait};
pub use reconcile::ReconcilePayloadWithoutTrait;
pub use step::{DispatchPayload, DispatchStep};
