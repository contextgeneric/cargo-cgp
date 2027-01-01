//! Naming the abstract type that a function reads a field as.

use cargo_cgp_facts::{
    CanNameItem, CanNameTrait, CanPrintTy, HasDefIdType, HasTraitRefType, HasTyType,
};
use cargo_cgp_phrase::with_arguments;
use cgp::prelude::*;

/// An associated type that an impl requires a field to have, over the context's types.
#[cgp_module(HasRequiredAssocTypeType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod required_assoc_type_types {
    use super::{HasDefIdType, HasTyType};

    /// The type `<Owner as Trait<Params…>>::Assoc`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RequiredAssocType {
        /// The type that the associated type is of, with its lifetimes erased.
        pub owner: Ty,
        /// The trait that declares it.
        pub trait_did: DefId,
        /// The associated type.
        pub assoc: DefId,
        /// The type parameters of the trait.
        pub params: Vec<Ty>,
    }
}

/// Reading the associated type that an impl requires a field to have.
#[cgp_component(RequiredAssocTypeReader)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasRequiredAssocTypeType.RequiredAssocType)]
pub trait CanReadRequiredAssocType {
    /// The associated type that the impl behind `parent` writes for the `Value` of `read`, one of
    /// its requirements, such as the `<App as HasScalarType>::Scalar` of
    /// `CopyField<UseContext>: ValueGetter<App, Symbol!("scalar"), Value = ..>`. It is the type as
    /// the impl writes it, and not what it resolves to.
    ///
    /// The impl is found as [`CanReadRequiredFieldType`](crate::CanReadRequiredFieldType) finds it.
    /// `None` when there is none, when it gives the value no type, and when that type is no
    /// associated type as a whole, as in `Option<<App as HasScalarType>::Scalar>`.
    fn required_assoc_type(&self, parent: TraitRef, read: TraitRef) -> Option<RequiredAssocType>;
}

/// The abstract type that a function reads a field as. Each part has the text that a message gives
/// it, so that it can be compared with the same part of a cause in the abstract type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReadAs {
    /// The abstract type's name, e.g. `Scalar`.
    pub name: String,
    /// The trait that declares it, with its arguments, e.g. `HasScalarType`.
    pub trait_name: String,
    /// The context that the type belongs to, e.g. `App`.
    pub context: String,
}

/// The associated type that the field of the getter `read` is read as, where the impl of `parent`
/// asks for the read, or `None` when the impl reads it as any other type.
///
/// Postcondition: that of [`CanReadRequiredAssocType`]. An associated type of an ordinary trait is
/// named too, since nothing but a cause in an abstract type compares with the answer.
///
/// Precondition: that of [`CanPrintTy`].
#[cgp_fn(CanNameReadAs)]
#[uses(CanReadRequiredAssocType, CanNameItem, CanNameTrait, CanPrintTy)]
#[use_type(HasTraitRefType.TraitRef, HasRequiredAssocTypeType.{open RequiredAssocType})]
pub fn read_as(&self, read: TraitRef, parent: Option<TraitRef>) -> Option<ReadAs> {
    let required: RequiredAssocType = self.required_assoc_type(parent?, read)?;
    let params: Vec<String> = required
        .params
        .into_iter()
        .map(|param| self.print_ty(param))
        .collect();
    Some(ReadAs {
        name: self.item_name(required.assoc),
        trait_name: with_arguments(&self.trait_name(required.trait_did), &params),
        context: self.print_ty(required.owner),
    })
}
