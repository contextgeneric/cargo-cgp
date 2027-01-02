//! The question of which types can be a context.

use cargo_cgp_facts::HasTyType;
use cgp::prelude::*;

/// Telling a type that can have wiring of its own.
#[cgp_component(ContextRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeContext {
    /// Whether a component that `ty` lacks can be a mistake in the wiring of `ty` itself: `ty` is a
    /// struct, an enum, or a union, and the program defines it or it has an entry of its own. An
    /// entry counts for every instance of a type, so one for `Vec<u8>` makes `Vec<u16>` a context.
    fn can_be_context(&self, ty: Ty) -> bool;
}
