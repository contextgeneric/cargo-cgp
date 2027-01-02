#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod describe;
mod dispatch_owner;
mod dispatched_trait;
mod fix;
mod group_cause;
mod groups;
mod help;
mod leaf_cases;
mod leaves;
mod payload;
mod payload_cause;
mod reconcile;
mod type_giver;
mod wired_owner;

pub use code::DEP_PAYLOAD_WITHOUT_TRAIT;
pub use describe::{DescribeFieldlessVariant, DescribePayloadWithoutTrait};
pub use dispatch_owner::{
    CanRecognizeUseContext, SearchDispatchedOwner, UseContextRecognizer,
    UseContextRecognizerComponent,
};
pub use dispatched_trait::{
    AutoDispatchRecognizer, AutoDispatchRecognizerComponent, CanRecognizeAutoDispatch,
};
pub use fix::PayloadFix;
pub use group_cause::{GroupFieldlessVariant, GroupPayloadWithoutTrait};
pub use help::{HelpFieldlessVariant, HelpPayloadWithoutTrait};
pub use leaf_cases::ClassifyPayload;
pub use leaves::{DispatchLeaf, FieldlessVariant, PayloadWithoutTrait};
pub use payload::{
    CanCheckVariant, CanFindPayloadImpl, CanReadFirstPayload, CanRecognizeLocalPayload,
    FirstPayloadReader, FirstPayloadReaderComponent, LocalPayloadRecognizer,
    LocalPayloadRecognizerComponent, PayloadImplFinder, PayloadImplFinderComponent, VariantChecker,
    VariantCheckerComponent,
};
pub use payload_cause::CanNamePayloadCause;
pub use reconcile::ReconcilePayloadWithoutTrait;
