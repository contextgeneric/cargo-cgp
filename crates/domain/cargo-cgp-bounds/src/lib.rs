#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod describe;
mod fix;
mod help;
mod leaves;

pub use code::{DEP_ASSOC_TYPE_MISMATCH, DEP_ORDINARY_BOUND, DEP_UNBOUNDED_PARAMETER};
pub use describe::{
    DescribeAssocTypeMismatch, DescribeBound, DescribeUnboundedParameter, assoc_type_noun,
};
pub use fix::{BoundHint, DispatchMismatchOwner};
pub use help::{HelpAssocTypeMismatch, HelpBound, HelpUnboundedParameter};
pub use leaves::{AssocTypeMismatch, Bound, BoundLeaf, UnboundedParameter};
