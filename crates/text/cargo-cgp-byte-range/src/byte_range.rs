//! A range of source bytes, which the readers of the compiler take from a `Span`.
//!
//! The comparisons follow `rustc_span`'s `Span::contains`, `Span::overlaps`, and
//! `Span::overlaps_or_adjacent`, which read only the byte offsets, so an expansion context never
//! decides them.

/// A half-open range of source bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ByteRange {
    /// The offset of the first byte.
    pub lo: u32,
    /// The offset just past the last byte.
    pub hi: u32,
}

impl ByteRange {
    /// Whether every byte of `other` lies in this range. An empty `other` needs only its position
    /// to lie within the range, ends included.
    pub fn contains(self, other: ByteRange) -> bool {
        self.lo <= other.lo && other.hi <= self.hi
    }

    /// Whether the two ranges share a byte, or an empty range lies strictly inside the other.
    pub fn overlaps(self, other: ByteRange) -> bool {
        self.lo < other.hi && other.lo < self.hi
    }

    /// Whether the two ranges share a byte or touch end to end.
    pub fn overlaps_or_adjacent(self, other: ByteRange) -> bool {
        self.lo <= other.hi && other.lo <= self.hi
    }
}
