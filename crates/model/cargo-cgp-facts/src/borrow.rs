//! The question of how a program borrows a field of a type.

use cargo_cgp_borrow_shape::BorrowShape;
use cgp::prelude::*;

use crate::HasTyType;

/// Reading the borrowed form of a type.
#[cgp_component(BorrowShapeReader)]
#[use_type(HasTyType.Ty)]
pub trait CanReadBorrowShape {
    /// The borrowed form that an implicit argument or a getter takes for a field of type `ty`.
    fn borrow_shape(&self, ty: Ty) -> BorrowShape;
}
