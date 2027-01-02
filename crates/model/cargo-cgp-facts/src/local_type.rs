//! The question of whether the program defines a type itself.

use cgp::prelude::*;

use crate::HasTyType;

/// Telling a type that the program can change from any other.
#[cgp_component(LocalTypeRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeLocalType {
    /// Whether `ty` is a struct, enum, or union that the crate being compiled defines, whatever its
    /// arguments are. A reference to such a type is not one.
    fn is_local_type(&self, ty: Ty) -> bool;
}
