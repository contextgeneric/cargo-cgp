//! The questions of which traits belong to CGP's extensible data.

use cgp::prelude::*;

use crate::HasDefIdType;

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
