#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod answer;
mod code;
mod delegate_leaf_shape;
mod describe;
mod fix;
mod help;
mod leaves;
mod reconcile;

pub use answer::RecognizeNotAProvider;
pub use code::{
    DEP_NOT_A_PROVIDER, DEP_PROVIDER_FOR_OTHER_ARGUMENTS, DEP_WIRING_WITHOUT_PROVIDER_FOR,
};
pub use delegate_leaf_shape::{DelegateLeafFacts, DelegateLeafShape, delegate_leaf_shape};
pub use describe::{
    DescribeNotAProvider, DescribeProviderForOtherArguments, DescribeWiringWithoutProviderFor,
};
pub use fix::{Adapter, CoreProviderHint, NotAProviderFix, ProvidedComponent};
pub use help::{HelpNotAProvider, HelpWiringWithoutProviderFor};
pub use leaves::{NotAProvider, ProviderForOtherArguments, ProviderLeaf, WiringWithoutProviderFor};
pub use reconcile::ReconcileNotAProvider;
