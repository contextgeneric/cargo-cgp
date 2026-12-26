//! The question of which definition a type is an instance of.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// Reading the definition behind a type.
#[cgp_component(TypeHeadReader)]
#[use_type(HasTyType.Ty, HasDefIdType.DefId)]
pub trait CanReadTypeHead {
    /// The struct, the enum, or the union that `ty` is an instance of, whatever its arguments are,
    /// or `None` for any other type, such as a tuple or a reference.
    fn type_head(&self, ty: Ty) -> Option<DefId>;
}
