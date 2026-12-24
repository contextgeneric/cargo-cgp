//! The question of which segments a type-level path has.

use cgp::prelude::*;

use crate::HasTyType;

/// Splitting a type-level path, such as the key of an `@`-entry, at its first segment.
#[cgp_component(PathSplitter)]
#[use_type(HasTyType.Ty)]
pub trait CanSplitPath {
    /// The first segment of the path `ty` and what follows it, or `None` when `ty` is no path with
    /// a segment. What follows is the path of the other segments, or the type that ends the path.
    ///
    /// Property: for all segments `A` and `B`, `Path!(@A.B)` splits into `A` and a path that splits
    /// into `B` and a type that does not split.
    fn split_path(&self, ty: Ty) -> Option<(Ty, Ty)>;
}
