//! The question of which bytes of the source a position covers.

use cargo_cgp_byte_range::ByteRange;
use cgp::prelude::*;

use crate::HasSpanType;

/// Reading the source bytes that a position covers.
#[cgp_component(ByteRangeReader)]
#[use_type(HasSpanType.Span)]
pub trait CanReadByteRange {
    /// The bytes that `span` covers, whichever macro expansion it comes from. So a caret and the
    /// span of a generated impl compare by their place in the source alone.
    ///
    /// Postcondition: the answer comes from `span` alone and asks the compiler nothing, so a stage
    /// can ask at any time.
    fn byte_range(span: Span) -> ByteRange;
}
