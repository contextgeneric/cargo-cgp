#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod describe;
mod error_kind_fix;
mod fix;
mod help;
mod leaves;
mod reconcile;

pub use code::DEP_SOURCE_WITHOUT_ERROR_KIND;
pub use describe::DescribeSourceWithoutErrorKind;
pub use error_kind_fix::{ErrorKindFacts, RaiserEntryFacts, error_kind_fix};
pub use fix::{ErrorKindFix, ErrorRoute, FormatTrait};
pub use help::HelpSourceWithoutErrorKind;
pub use leaves::{ErrorLeaf, SourceWithoutErrorKind};
pub use reconcile::ReconcileSourceWithoutErrorKind;
