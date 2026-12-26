//! The question of which field or variant a tag names.

use cgp::prelude::*;

use crate::HasTyType;

/// Naming the field or the variant of a tag.
#[cgp_component(MemberNamer)]
#[use_type(HasTyType.Ty)]
pub trait CanNameMember {
    /// The field or the variant that `tag` names: the string of a `Symbol!`, or the position of an
    /// `Index`, such as `1`, for the field of a tuple struct. `None` for any other type, and for an
    /// `Index` whose position is a parameter.
    fn member_name(&self, tag: Ty) -> Option<String>;
}
