//! The question of which name a type-level string spells.

use cgp::prelude::*;

use crate::HasTyType;

/// Decoding a type-level string, such as the tag of a named field or a segment of a path.
#[cgp_component(SymbolDecoder)]
#[use_type(HasTyType.Ty)]
pub trait CanDecodeSymbol {
    /// The string that `ty` spells, or `None` when `ty` is no type that CGP's `Symbol!` writes.
    ///
    /// Property: for all strings `s`, the type `Symbol!(s)` decodes to `Some(s)`.
    fn decode_symbol(&self, ty: Ty) -> Option<String>;
}
