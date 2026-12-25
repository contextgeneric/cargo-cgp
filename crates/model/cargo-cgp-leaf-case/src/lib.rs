#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod first_take;
mod leaf_case;
mod own_cause;

pub use leaf_case::{CanClassifyLeafCase, LeafCaseClassifier, LeafCaseClassifierComponent};
pub use own_cause::{
    CanExplainFailedCheck, CanFindOwnCause, FailedCheckExplainer, FailedCheckExplainerComponent,
    OwnCauseFinder, OwnCauseFinderComponent,
};
