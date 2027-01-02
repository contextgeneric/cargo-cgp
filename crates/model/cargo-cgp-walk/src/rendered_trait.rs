//! The question of how a trait with its arguments reads in a message.

use cargo_cgp_facts::HasTraitRefType;
use cgp::prelude::*;

/// Writing a trait with its arguments.
#[cgp_component(TraitRenderer)]
#[use_type(HasTraitRefType.TraitRef)]
pub trait CanRenderTrait {
    /// The trait of `bound` by its name, with its arguments after the first `skip` types, such as
    /// `CanShow<'_, u8>`. The type that the bound is on counts as the first, so a consumer trait
    /// reads as the program writes it with a `skip` of one, and a provider trait, without its
    /// context, with one of two. A trait without an argument left is its name alone.
    ///
    /// Each type reads as [`CanRenderTy`](cargo_cgp_facts::CanRenderTy) writes it, under the
    /// precondition that it has. A lifetime reads by its name, or as `'_` when it is erased, and is
    /// never left out.
    fn render_trait(&self, bound: TraitRef, skip: usize) -> String;
}
