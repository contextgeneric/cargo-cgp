#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod symbol;
mod types;

pub use symbol::{CanDecodeSymbol, SymbolDecoder, SymbolDecoderComponent};
pub use types::{
    DefIdTypeProvider, DefIdTypeProviderComponent, HasDefIdType, HasObligationType,
    HasTraitRefType, HasTyType, ObligationTypeProvider, ObligationTypeProviderComponent,
    TraitRefTypeProvider, TraitRefTypeProviderComponent, TyTypeProvider, TyTypeProviderComponent,
};
