//! The question of which operation of extensible data a requirement is for.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

/// A requirement on extensible data, over the context's types.
#[cgp_module(HasDataBoundType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod data_bound_types {
    use super::{HasDefIdType, HasTyType};

    /// The parts of a requirement such as `Extractor: ExtractField<Symbol!("Circle")>`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct DataBound {
        /// The trait itself.
        pub trait_did: DefId,
        /// The type that has to implement the trait, with its lifetimes erased.
        pub owner: Ty,
        /// What the trait does with the type.
        pub operation: DataOperation,
    }

    /// An operation whose requirement a field or a variant explains. A tag is the type that the
    /// requirement names the field or the variant by, which a program can write as it likes.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum DataOperation {
        /// `UpdateField`, which puts the field of the tag into another state on a builder.
        UpdateField(Ty),
        /// `FinalizeBuild`, which turns a builder into its struct.
        FinalizeBuild,
        /// `ExtractField`, which takes the variant of the tag from an extractor.
        ExtractField(Ty),
        /// `FinalizeExtract`, which ends a match on an extractor without a variant left.
        FinalizeExtract,
        /// `FromVariant`, which builds an enum from the variant of the tag.
        FromVariant(Ty),
        /// Any other trait of extensible data.
        Other,
    }
}

/// Reading a requirement on extensible data.
#[cgp_component(DataBoundReader)]
#[prefix(@cargo_cgp.data in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasDataBoundType.DataBound)]
pub trait CanReadDataBound {
    /// The parts of `bound` when its trait is one of CGP's extensible data, as
    /// [`CanRecognizeDataTrait`](cargo_cgp_facts::CanRecognizeDataTrait) tells, or `None` for any
    /// other trait, a program's own of the same name included.
    fn data_bound(&self, bound: TraitRef) -> Option<DataBound>;
}
