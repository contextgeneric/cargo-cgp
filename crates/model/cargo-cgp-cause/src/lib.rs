#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod answer_no;
mod capped_list;
mod causes;
mod clear_fix;
mod code;
mod data_state;
mod describe;
mod fieldless_variant;
mod group_cause;
mod grouped;
mod help;
mod holds_cause;
mod leaf_type;
mod merge_helps;
mod node;
mod omit_step;
mod reconcile;
mod unchanged;
mod unimplemented_provider;

pub use answer_no::AnswerNo;
pub use capped_list::{MERGED_CAUSE_NAMES, capped_list};
pub use causes::{CanMergeCauses, CanOmitStepOfCauses, Cause, Causes};
pub use clear_fix::{CanClearFix, CauseIdentity, FixClearer, FixClearerComponent, ResetField};
pub use code::{
    DEP_CONSUMER_TRAIT_IMPL, DEP_DISPATCH_STEP, DEP_PROVIDER_TRAIT_IMPL, DEP_REDIRECT_LOOKUP,
    DEP_TRAIT_IMPL,
};
pub use data_state::{
    CanRecognizeDataState, DataStateRecognizer, DataStateRecognizerComponent, IsDataState,
};
pub use describe::{CanDescribeCause, CauseDescriber, CauseDescriberComponent, DependencyTreeLeaf};
pub use fieldless_variant::{
    CanNameFieldlessVariant, FieldlessVariantNamer, FieldlessVariantNamerComponent,
};
pub use group_cause::{CanGroupCause, CauseGrouper, CauseGrouperComponent, NeverGrouped};
pub use grouped::{Group, Grouped, Help, WordGroup};
pub use help::{CanHelpCause, CauseHelper, CauseHelperComponent, NoHelp};
pub use holds_cause::HoldsCause;
pub use leaf_type::{HasLeafType, LeafTypeProvider, LeafTypeProviderComponent};
pub use merge_helps::merge_helps;
pub use node::{ChainNode, DepNode, EMPTY_PRODUCT, HasChainTypes, RenderNode, Subject};
pub use omit_step::{CanOmitStep, StepOmitter, StepOmitterComponent};
pub use reconcile::{
    CanReconcileCause, CauseReconciler, CauseReconcilerComponent, KeepAgreedField, keep_agreed,
};
pub use unchanged::LeaveUnchanged;
pub use unimplemented_provider::{
    CanRecognizeUnimplementedProvider, UnimplementedProviderRecognizer,
    UnimplementedProviderRecognizerComponent,
};
