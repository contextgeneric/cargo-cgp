#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod copied_field;
mod field;
mod near_miss;
mod readers;
mod required_type;

pub use copied_field::{AskSolverForClone, ReadCopyClause, ReadOwnedGetter};
pub use field::{
    ReadBuilderTarget, ReadFieldDeclaration, ReadHasFieldBound, ReadStructKind, SearchDerefImpls,
    SearchNamedFields, deref_target, field_type, has_named_fields,
};
pub use near_miss::{CompareDeclaredNames, ReadTuplePosition, similar_field, tuple_index_tag};
pub use readers::FieldReaders;
pub use required_type::{ReadAssocConstraintOfImpl, ReadConstraintOfImpl, required_field_type};
