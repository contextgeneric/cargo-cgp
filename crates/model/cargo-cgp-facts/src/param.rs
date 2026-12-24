//! The question of whether a type is, or holds, a generic parameter.

use cgp::prelude::*;

use crate::HasTyType;

/// Telling whether a type is, or holds, a parameter of its impl.
#[cgp_component(ParamRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeParam {
    /// Whether `ty` is a type parameter itself, as the key of an entry for every key is.
    fn is_type_param(&self, ty: Ty) -> bool;

    /// Whether `ty` is or holds a parameter of the impl that names it: a type, a lifetime, or a
    /// constant.
    fn holds_param(&self, ty: Ty) -> bool;
}
