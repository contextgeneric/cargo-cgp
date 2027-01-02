#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod abstract_type_bound;
mod assoc_type;
mod code;
mod describe;
mod dyn_field;
mod fix;
mod help;
mod leaf_cases;
mod leaves;
mod ordinary_bound;

pub use abstract_type_bound::{
    CanNameAbstractTypeBound, CanReadUseType, HasUseTypeProviderType, UseTypeProvider,
    UseTypeReader, UseTypeReaderComponent,
};
pub use assoc_type::{
    CanFindDispatchedOwner, CanNameAssocTypeMismatch, DispatchedOwner, DispatchedOwnerFinder,
    DispatchedOwnerFinderComponent, HasDispatchedOwnerType,
};
pub use code::{
    DEP_ABSTRACT_TYPE_BOUND, DEP_ASSOC_TYPE_MISMATCH, DEP_ORDINARY_BOUND, DEP_UNBOUNDED_PARAMETER,
};
pub use describe::{
    DescribeAbstractTypeBound, DescribeAssocTypeMismatch, DescribeBound, DescribeUnboundedParameter,
};
pub use dyn_field::{
    CanDecideDynBoundHint, CanReadDynProvider, CanRecognizeDynTrait, DynProvider,
    DynProviderReader, DynProviderReaderComponent, DynTraitRecognizer, DynTraitRecognizerComponent,
    HasDynProviderType,
};
pub use fix::{BoundHint, DispatchMismatchOwner};
pub use help::{HelpAssocTypeMismatch, HelpBound, HelpUnboundedParameter};
pub use leaf_cases::{
    ClassifyAbstractTypeBound, ClassifyAssocType, ClassifyOrdinaryBound, ClassifyRemainingMismatch,
};
pub use leaves::{AbstractTypeBound, AssocTypeMismatch, Bound, BoundLeaf, UnboundedParameter};
pub use ordinary_bound::{
    BoundPrinter, BoundPrinterComponent, CanNameOrdinaryBound, CanPrintBound,
};
