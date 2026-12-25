#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod enum_facts;
mod record_rejected_variant;
mod rejected_enums_decision;
mod signals;

pub use enum_facts::{
    CanListLocalEnums, HasLocalEnumType, LocalEnum, LocalEnumLister, LocalEnumListerComponent,
};
pub use record_rejected_variant::{HasRejectedVariantSpans, RecordRejectedVariant};
pub use rejected_enums_decision::RejectedEnums;
pub use signals::is_rejected_variant_text;
