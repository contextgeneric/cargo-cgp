//! The questions of which field or variant an operation names, and which one a program meant.

use cargo_cgp_facts::{HasProjectionMismatchType, HasTyType};
use cargo_cgp_partial::Marker;
use cgp::prelude::*;

/// Naming the field or the variant of a tag.
#[cgp_component(MemberNamer)]
#[use_type(HasTyType.Ty)]
pub trait CanNameMember {
    /// The field or the variant that `tag` names: the string of a `Symbol!`, or the position of an
    /// `Index`, such as `1`, for the field of a tuple struct. `None` for any other type, and for an
    /// `Index` whose position is a parameter.
    fn member_name(&self, tag: Ty) -> Option<String>;
}

/// Finding the variant that a program meant by a name.
#[cgp_component(SimilarVariantFinder)]
#[use_type(HasTyType.Ty)]
pub trait CanFindSimilarVariant {
    /// The variant of the enum `owner` whose name is a likely slip of `name`, such as `Circle` for
    /// `circle`: the closest one, and the first declared among several that are as close.
    ///
    /// `None` when no name is close, and when `owner` is no enum. A variant of exactly the name
    /// `name` is no slip of it.
    fn similar_variant(&self, owner: Ty, name: &str) -> Option<String>;
}

/// Reading the state that an update needs a field to be in.
#[cgp_component(RequiredStateReader)]
#[use_type(HasProjectionMismatchType.ProjectionMismatch)]
pub trait CanReadRequiredState {
    /// The state in which the update behind `mismatch` has to find its field, or `None` when the
    /// mismatch is on another associated type of the update than its `Mapper`.
    ///
    /// The state is [`Marker::Other`] for a type that is no marker of CGP's own, one that only
    /// stands for a marker included.
    ///
    /// Precondition: `mismatch` is on CGP's `UpdateField`.
    fn required_state(&self, mismatch: &ProjectionMismatch) -> Option<Marker>;
}
