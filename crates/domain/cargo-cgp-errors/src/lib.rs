#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod describe;
mod fix;
mod help;
mod leaf_cases;
mod leaves;
mod raiser_route;
mod reconcile;
mod source_cause;
mod source_questions;

pub use code::DEP_SOURCE_WITHOUT_ERROR_KIND;
pub use describe::DescribeSourceWithoutErrorKind;
pub use fix::{ErrorKindFix, ErrorRoute, FormatTrait};
pub use help::HelpSourceWithoutErrorKind;
pub use leaf_cases::ClassifySource;
pub use leaves::{ErrorLeaf, SourceWithoutErrorKind};
pub use raiser_route::{CanReadRaiserEntry, RaiserEntryReader, RaiserEntryReaderComponent};
pub use reconcile::ReconcileSourceWithoutErrorKind;
pub use source_cause::CanNameSourceCause;
pub use source_questions::{
    CanCheckFormat, CanFindTypeWithoutError, CanFindTypeWithoutKind, CanReadRaiser, FormatChecker,
    FormatCheckerComponent, HasRaiserType, Raiser, RaiserReader, RaiserReaderComponent,
    TypeWithoutErrorFinder, TypeWithoutErrorFinderComponent, TypeWithoutKindFinder,
    TypeWithoutKindFinderComponent,
};
