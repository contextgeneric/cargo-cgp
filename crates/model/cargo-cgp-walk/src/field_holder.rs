//! The question of which types can have the field that a requirement reads.

use cargo_cgp_facts::HasTyType;
use cgp::prelude::*;

/// Telling a type that can have a field from any other.
#[cgp_component(FieldHolderRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeFieldHolder {
    /// Whether `ty` is a struct, or a reference to one, which gives the fields of the struct. The
    /// struct can be of any crate. An enum, a union, and a type without a declaration, such as
    /// `u8`, have no field that a program could add or name.
    fn can_have_fields(&self, ty: Ty) -> bool;
}
