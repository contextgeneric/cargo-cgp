//! The questions of whether a type is, or holds, a generic parameter, and of what it is called.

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

/// Naming a type parameter.
#[cgp_component(TypeParamNamer)]
#[use_type(HasTyType.Ty)]
pub trait CanNameTypeParam {
    /// The name of the type parameter that `ty` is, or `None` when it is another type.
    fn type_param_name(&self, ty: Ty) -> Option<String>;
}
