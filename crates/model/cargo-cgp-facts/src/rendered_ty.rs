//! The question of how a type reads in a message.

use cgp::prelude::*;

use crate::HasTyType;

/// Writing a type for a message.
#[cgp_component(TyRenderer)]
#[use_type(HasTyType.Ty)]
pub trait CanRenderTy {
    /// The type `ty` as a message names it. It prints as in the compiler's own messages, by its
    /// shortest path, except for these:
    ///
    /// - A list of types reads as the macro that writes it: `Product![…]` or `Sum![…]`, or
    ///   `Struct!` or `Enum!` where each element is a field or a variant. The elements read this
    ///   way too, and so do the elements of a tuple.
    /// - A type that a call leaves open reads as `_`.
    ///
    /// A list with elements inside another type, such as the argument of a `Vec`, keeps the
    /// compiler's form, which the text passes over the whole message rewrite. An empty list reads
    /// as `Product![]` or `Sum![]` at any depth.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn render_ty(&self, ty: Ty) -> String;
}
