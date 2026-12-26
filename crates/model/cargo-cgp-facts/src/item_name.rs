//! The questions of what a definition, a trait, and a type are called.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// Naming a definition.
#[cgp_component(ItemNamer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanNameItem {
    /// The name of `item` as its declaration writes it, without its path.
    ///
    /// Precondition: `item` has a name, as a trait or a struct has and an impl has not.
    fn item_name(&self, item: DefId) -> String;
}

/// Naming a trait as a message writes it.
#[cgp_component(TraitNamer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanNameTrait {
    /// The name of the trait `trait_did` without its arguments, with the path of its module where
    /// another item has the same name, such as `metric::HasHeight`. A step of a chain names its
    /// trait alike, so a cause and the step above it name one trait in one way.
    ///
    /// Precondition: that of [`CanPrintTy`](crate::CanPrintTy).
    fn trait_name(&self, trait_did: DefId) -> String;
}

/// Naming a type by its definition.
#[cgp_component(TypeNamer)]
#[use_type(HasTyType.Ty)]
pub trait CanNameType {
    /// The name of the struct, enum, or union `ty` as its declaration writes it, without its path
    /// and its arguments, such as `GreeterComponent` for the key of a component. `None` for a type
    /// of another kind, such as a primitive or a reference.
    fn type_name(&self, ty: Ty) -> Option<String>;
}
