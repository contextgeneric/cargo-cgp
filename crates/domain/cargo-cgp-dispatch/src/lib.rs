#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod bound_parts;
mod code;
mod describe;
mod dispatch_owner;
mod dispatched_trait;
mod fix;
mod groups;
mod help;
mod leaves;
mod payload;
mod payload_cause;
mod reconcile;
mod wired_owner;

pub use bound_parts::{
    BoundParts, BoundPartsReader, BoundPartsReaderComponent, CanReadBoundParts, HasBoundPartsType,
};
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
pub use help::{HelpFieldlessVariant, HelpPayloadWithoutTrait};
pub use leaves::{DispatchLeaf, FieldlessVariant, PayloadWithoutTrait};
pub use payload::{
    CanCheckVariant, CanFindPayloadImpl, CanRecognizeLocalPayload, LocalPayloadRecognizer,
    LocalPayloadRecognizerComponent, PayloadImplFinder, PayloadImplFinderComponent, VariantChecker,
    VariantCheckerComponent,
};
pub use payload_cause::CanNamePayloadCause;
pub use reconcile::ReconcilePayloadWithoutTrait;
pub use wired_owner::{CanReadProviderBound, ProviderBoundReader, ProviderBoundReaderComponent};
