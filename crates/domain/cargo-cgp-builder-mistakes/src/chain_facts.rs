//! What the decision on a composite's steps asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// Telling the impl of a composite from any other.
#[cgp_component(CompositeImplRecognizer)]
#[prefix(@cargo_cgp.builder_mistakes in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeCompositeImpl {
    /// Whether the impl `impl_did` is of this crate and `#[cgp_builder]` wrote it. The macro is
    /// known by its definition, so an import under another name changes nothing. An impl of the
    /// same shape that the program writes does not count.
    fn is_composite_impl(&self, impl_did: DefId) -> bool;
}

/// Listing the types that an impl's bounds set.
#[cgp_component(OutputBoundLister)]
#[prefix(@cargo_cgp.builder_mistakes in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanListOutputBounds {
    /// The bounds of the impl `impl_did` that set an associated type to a type, in the compiler's
    /// order, each as the trait, the type that the bound is on, and the type that it sets.
    /// `Self: BuildConfig<Output = WithConfig>` gives `BuildConfig`, `Self`, and `WithConfig`,
    /// whatever name the associated type has. A bound that sets none is left out.
    ///
    /// The trait is the one that declares the associated type, which can be a supertrait of the one
    /// that the bound names. Its arguments are left out, and so is what the bound sets to a
    /// constant.
    fn output_bounds(&self, impl_did: DefId) -> Vec<(DefId, Ty, Ty)>;
}
