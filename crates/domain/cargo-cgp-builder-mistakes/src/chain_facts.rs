//! What the decision on a composite's steps asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// Telling the impl of a composite from any other.
#[cgp_component(CompositeImplRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeCompositeImpl {
    /// Whether the impl `impl_did` is of this crate and `#[cgp_builder]` wrote it. The macro is
    /// known by the last segment of the path that calls it, so an import under another name hides
    /// it, and another attribute macro of the same name counts. An impl of the same shape that the
    /// program writes does not.
    fn is_composite_impl(&self, impl_did: DefId) -> bool;
}

/// Listing the traits that give a type in an impl's bounds.
#[cgp_component(OutputTraitLister)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanListOutputTraits {
    /// The traits whose associated type a bound of the impl `impl_did` sets to exactly `output`, in
    /// the compiler's order of those bounds, once for each bound.
    /// `Self: BuildConfig<Output = WithConfig>` gives `BuildConfig` for `WithConfig`, whatever type
    /// the bound is on and whatever name the associated type has.
    ///
    /// The trait is the one that declares the associated type, which can be a supertrait of the one
    /// that the bound names.
    fn output_traits(&self, impl_did: DefId, output: Ty) -> Vec<DefId>;
}
