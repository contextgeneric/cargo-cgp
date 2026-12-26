//! Where a sequence starts to repeat itself.

use cargo_cgp_walk::repeating_tail;

/// Every sequence of up to `longest` items, each one of two.
fn short_sequences(longest: u32) -> impl Iterator<Item = Vec<bool>> {
    (0..=longest).flat_map(|len| {
        (0..2_u32.pow(len)).map(move |bits| (0..len).map(|at| bits >> at & 1 == 1).collect())
    })
}

/// Whether `part` is one round after round, of two whole rounds at least.
fn repeats(part: &[bool]) -> bool {
    (1..=part.len() / 2).any(|round| {
        let whole: Vec<bool> = part[..round]
            .iter()
            .copied()
            .cycle()
            .take(part.len())
            .collect();
        whole == part
    })
}

// Property: the postcondition of `repeating_tail`: the first end part that repeats itself is given,
//   and `None` where none does. The first round, written out to the length of a part, is the model.
#[test]
fn the_longest_repeating_end_is_found() {
    for items in short_sequences(9) {
        let model = (0..items.len()).find(|&start| repeats(&items[start..]));
        assert_eq!(repeating_tail(&items), model, "{items:?}");
    }
}
