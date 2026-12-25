#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod machinery;

pub use machinery::{
    CanRecognizeFieldAccess, CanRecognizeProviderCheck, CanRecognizeTableLookup,
    FieldAccessRecognizer, FieldAccessRecognizerComponent, ProviderCheckRecognizer,
    ProviderCheckRecognizerComponent, TableLookupRecognizer, TableLookupRecognizerComponent,
};
