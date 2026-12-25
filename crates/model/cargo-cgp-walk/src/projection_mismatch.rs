//! The question of which associated type keeps an impl from applying.

use cargo_cgp_facts::{HasObligationType, HasProjectionMismatchType};
use cgp::prelude::*;

/// Finding an associated type that is another one than an impl requires.
#[cgp_component(ProjectionMismatchFinder)]
#[use_type(HasObligationType.Obligation, HasProjectionMismatchType.ProjectionMismatch)]
pub trait CanFindProjectionMismatch {
    /// An associated type that the impl which `obligation` goes through requires to be another type
    /// than it is, or `None` when there is none, or no impl.
    ///
    /// The impl is the one whose bounds
    /// [`CanReadImplObligations`](cargo_cgp_facts::CanReadImplObligations) lists. Of several such
    /// types, the type of a field comes first, and then the one that the program wrote first. A
    /// requirement that holds a parameter which neither `obligation` nor the impl settles is passed
    /// over.
    ///
    /// A requirement over every lifetime, as `for<'a> App: HasPart<&'a str, Part = u8>` is, leaves
    /// that lifetime in the answer without its `for<'a>`. The trait of such an answer cannot stand
    /// for an obligation again.
    ///
    /// The answer says nothing of the trait bounds of the impl, which can fail too.
    fn projection_mismatch(&self, obligation: Obligation) -> Option<ProjectionMismatch>;
}
