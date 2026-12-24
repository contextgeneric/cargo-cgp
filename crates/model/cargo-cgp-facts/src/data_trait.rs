//! The questions of which traits belong to CGP's extensible data, and of which types can gain one.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// Telling a trait of CGP's extensible data from any other.
#[cgp_component(DataTraitRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeDataTrait {
    /// Whether `trait_did` is a trait by which CGP builds, matches, or converts a struct or an enum
    /// by its fields and variants. The traits that read one field, such as `HasField`, count too.
    /// The tool takes every trait of the crates `cgp-field` and `cgp-field-extra` for one.
    fn is_data_trait(&self, trait_did: DefId) -> bool;
}

/// Naming the derive that a type lacks.
#[cgp_component(DataDeriveNamer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanNameDataDerive {
    /// The derive that implements the trait `trait_did`, such as `HasFields`, or `None` when
    /// `trait_did` is none of the data traits that a derive alone implements. A type that does not
    /// implement such a trait lacks this derive.
    fn data_derive(&self, trait_did: DefId) -> Option<&'static str>;
}

/// Checking whether a type can gain a derive.
#[cgp_component(DeriveChecker)]
#[use_type(HasTyType.Ty)]
pub trait CanCheckDerive {
    /// Whether the program can add `derive` to the declaration of `ty`: the crate being compiled
    /// declares `ty` itself, and the derive accepts its kind. `ExtractField` and `FromVariant`
    /// accept an enum, `BuildField` a struct, and `HasFields` either.
    ///
    /// None fits a union or a type without a declaration, such as a primitive or a reference.
    ///
    /// Precondition: `derive` is one that [`CanNameDataDerive`] names.
    fn derive_applies(&self, ty: Ty, derive: &str) -> bool;
}
