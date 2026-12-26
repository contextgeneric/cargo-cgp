//! Finding where a sequence starts to repeat itself.

/// Where the part of `items` starts that repeats the same items round after round up to the end, or
/// `None` when no end part holds two whole rounds.
///
/// The last round may be cut short, as the path of a walk is that stops at a fixed depth.
///
/// Postcondition: `Some(start)` gives the longest such part. For some length of a round, at least
/// two rounds fit after `start`, and each item after `start` equals the one a round later.
pub fn repeating_tail<Item: PartialEq>(items: &[Item]) -> Option<usize> {
    let start_for = |round: usize| {
        let mut pairs = std::iter::zip(items, &items[round..]);
        let start = pairs
            .rposition(|(item, later)| item != later)
            .map_or(0, |at| at + 1);
        (items.len() - start >= 2 * round).then_some(start)
    };
    (1..=items.len() / 2).filter_map(start_for).min()
}
