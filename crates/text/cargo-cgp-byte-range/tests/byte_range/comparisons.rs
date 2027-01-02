//! Tests for the comparisons of byte ranges. The reference model of a range is the set of bytes it
//! holds, independent of the comparisons under test.

use std::collections::BTreeSet;

use cargo_cgp_byte_range::ByteRange;

fn range(lo: u32, hi: u32) -> ByteRange {
    ByteRange { lo, hi }
}

fn bytes(range: ByteRange) -> BTreeSet<u32> {
    (range.lo..range.hi).collect()
}

/// Every non-empty range within the first six bytes.
fn small_ranges() -> Vec<ByteRange> {
    (0..6)
        .flat_map(|lo| (lo + 1..=6).map(move |hi| range(lo, hi)))
        .collect()
}

// Property: for all non-empty a and b, a.contains(b) == (bytes(b) ⊆ bytes(a)).
#[test]
fn contains_matches_the_byte_sets_on_small_ranges() {
    for a in small_ranges() {
        for b in small_ranges() {
            assert_eq!(a.contains(b), bytes(b).is_subset(&bytes(a)), "{a:?} {b:?}");
        }
    }
}

// Property: for all non-empty a and b, a.overlaps(b) == (bytes(a) ∩ bytes(b) is not empty).
#[test]
fn overlaps_matches_the_byte_sets_on_small_ranges() {
    for a in small_ranges() {
        for b in small_ranges() {
            let shared = !bytes(a).is_disjoint(&bytes(b));
            assert_eq!(a.overlaps(b), shared, "{a:?} {b:?}");
        }
    }
}

// Property: for all non-empty a and b, a.overlaps_or_adjacent(b) holds when they share a byte or
// one ends where the other starts.
#[test]
fn overlaps_or_adjacent_adds_touching_ranges_on_small_ranges() {
    for a in small_ranges() {
        for b in small_ranges() {
            let touching = !bytes(a).is_disjoint(&bytes(b)) || a.hi == b.lo || b.hi == a.lo;
            assert_eq!(a.overlaps_or_adjacent(b), touching, "{a:?} {b:?}");
        }
    }
}

// Property (assumed from `rustc_span`'s definitions, which these comparisons follow): an empty
// range overlaps only a range it lies strictly inside, and is contained in a range holding its
// position, ends included.
#[test]
fn an_empty_range_overlaps_only_strictly_inside_and_is_contained_up_to_the_ends() {
    let outer = range(2, 5);
    for (position, overlaps, contained) in [
        (1, false, false),
        (2, false, true),
        (3, true, true),
        (5, false, true),
        (6, false, false),
    ] {
        let empty = range(position, position);
        assert_eq!(outer.overlaps(empty), overlaps, "overlap at {position}");
        assert_eq!(
            outer.contains(empty),
            contained,
            "containment at {position}"
        );
    }
}
