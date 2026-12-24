#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod describe;
mod field_issue;
mod fix;
mod groups;
mod help;
mod leaves;
mod reconcile;

pub use code::{
    DEP_COPIED_FIELD_NOT_COPY, DEP_FIELD_TYPE_MISMATCH, DEP_MISSING_FIELD,
    DEP_UNIMPLEMENTED_ACCESSOR,
};
pub use describe::{
    DescribeCopiedFieldNotCopy, DescribeField, DescribeFieldTypeMismatch, DescribeUnderivedFields,
};
pub use field_issue::FieldIssue;
pub use fix::{CopiedFieldFix, FieldFix};
pub use help::{HelpCopiedFieldNotCopy, HelpField, HelpUnderivedFields};
pub use leaves::{CopiedFieldNotCopy, Field, FieldLeaf, FieldTypeMismatch, UnderivedFields};
pub use reconcile::{ReconcileCopiedFieldNotCopy, ReconcileField};
