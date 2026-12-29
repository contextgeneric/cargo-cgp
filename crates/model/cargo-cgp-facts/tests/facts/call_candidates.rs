//! Which of several traits a method call means.

use cargo_cgp_facts::narrow_candidates;

/// A trait with the method, as the two answers that the choice asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Candidate {
    place: usize,
    fits: bool,
    is_wired: bool,
}

// Property: the postcondition of `narrow_candidates`. A candidate is left out exactly when another
//   one fits and it does not, or when it is as good there and another such one is wired and it is
//   not. The order stays.
// Concern: two traits of one method were told apart by the order in which the program defines them.
// Handled: every combination of the answers for two traits comes in both orders.
#[test]
fn the_arguments_decide_before_the_wiring() {
    let answers = [(true, true), (true, false), (false, true), (false, false)];
    for first in answers {
        for second in answers {
            let candidates: Vec<_> = [first, second]
                .into_iter()
                .enumerate()
                .map(|(place, (fits, is_wired))| Candidate {
                    place,
                    fits,
                    is_wired,
                })
                .collect();
            // `true` stands above `false`, and the first answer decides before the second.
            let expected: Vec<_> = match first.cmp(&second) {
                std::cmp::Ordering::Greater => vec![candidates[0]],
                std::cmp::Ordering::Less => vec![candidates[1]],
                std::cmp::Ordering::Equal => candidates.clone(),
            };
            let left = narrow_candidates(candidates, |it| it.fits, |it| it.is_wired);
            assert_eq!(left, expected, "{first:?}, {second:?}");
        }
    }
}
