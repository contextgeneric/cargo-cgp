#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod chain_facts;
mod code;
mod composite_step;
mod composite_step_decision;
mod composite_step_stage;

pub use chain_facts::{
    CanListOutputTraits, CanRecognizeCompositeImpl, CompositeImplRecognizer,
    CompositeImplRecognizerComponent, OutputTraitLister, OutputTraitListerComponent,
};
pub use code::COMPOSITE_STEP_OUT_OF_ORDER;
pub use composite_step::{
    CompositeStepOutOfOrder, PlanCompositeStepOutOfOrder, composite_step_out_of_order_help,
    plan_composite_step_out_of_order,
};
pub use composite_step_decision::{ClassifyCompositeStepOutOfOrder, ProducerOf};
pub use composite_step_stage::CompositeStepOutOfOrderStage;
