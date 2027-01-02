//! Which causes of a growing lookup are left out as repeats.

use cargo_cgp_walk::first_round_causes;

/// Every list of up to `most` of `items`.
fn lists<Item: Copy>(items: &[Item], most: usize) -> Vec<Vec<Item>> {
    let mut found = vec![Vec::new()];
    let mut longest = found.clone();
    for _ in 0..most {
        longest = longest
            .iter()
            .flat_map(|list| items.iter().map(|item| [&list[..], &[*item]].concat()))
            .collect();
        found.extend(longest.iter().cloned());
    }
    found
}

// Concern: a cause on a trait that no earlier round lacks is a mistake of its own.
// Handled: only an earlier cause on the same trait leaves one out.
// Property: the postcondition of `first_round_causes`, for every list of up to three causes, each
//   on one of two traits in one of three rounds, or without a place. The model finds the first
//   round of each trait, and keeps its causes.
#[test]
fn the_first_round_of_each_trait_stays() {
    let causes: Vec<_> = ["IsNamed", "HasField"]
        .into_iter()
        .flat_map(|required| [0, 1, 2].map(|round| Some((required, round))))
        .chain([None])
        .collect();
    for list in lists(&causes, 3) {
        let first = |required| {
            let of_trait = list
                .iter()
                .flatten()
                .filter(|(other, _)| *other == required);
            of_trait.map(|(_, round)| *round).min()
        };
        let (named, field) = (first("IsNamed"), first("HasField"));
        let mut expected = list.clone();
        expected.retain(|place| match place {
            None => true,
            Some(("IsNamed", round)) => Some(*round) == named,
            Some((_, round)) => Some(*round) == field,
        });
        let found = first_round_causes(list.clone(), |cause| *cause);
        assert_eq!(found, expected, "{list:?}");
    }
}
