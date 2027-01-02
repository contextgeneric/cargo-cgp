//! The question of which parameters a trait takes.

use cgp::prelude::*;

use crate::HasDefIdType;

/// A generic parameter of a trait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitParam {
    /// Its name.
    pub name: String,
    /// Whether it is a type, and not a lifetime or a constant.
    pub is_type: bool,
}

/// Listing the parameters of a trait.
#[cgp_component(TraitParamLister)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListTraitParams {
    /// The generic parameters of the trait `trait_did` without `Self`: the lifetimes, and then the
    /// types and the constants, each in the order of the declaration.
    fn trait_params(&self, trait_did: DefId) -> Vec<TraitParam>;
}
