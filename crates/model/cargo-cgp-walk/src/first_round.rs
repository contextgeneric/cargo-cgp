//! Leaving out the causes that each further round of a growing lookup repeats.

/// `causes` without those that only repeat, for a larger type, what an earlier round lacks already.
/// `placed` gives the trait that a cause is about, and the round of the lookup that it is in. It
/// gives `None` for a cause that does not grow with the lookup, which always stays.
///
/// A trait can be lacked by one type of an earlier round and by another of a later one, and the
/// second is then left out too. So whoever shows the result has to say that the lookup grows.
///
/// Postcondition: the result holds exactly the causes without a place, and those for which no other
/// one on the same trait has a smaller round, in their order.
pub fn first_round_causes<Cause, Trait: PartialEq>(
    causes: Vec<Cause>,
    placed: impl Fn(&Cause) -> Option<(Trait, usize)>,
) -> Vec<Cause> {
    let places: Vec<_> = causes.iter().map(placed).collect();
    let is_first = |at: usize| {
        places[at].as_ref().is_none_or(|(required, round)| {
            let mut others = places.iter().flatten();
            others.all(|(other, earlier)| other != required || earlier >= round)
        })
    };
    let causes = causes.into_iter().enumerate();
    causes
        .filter(|(at, _)| is_first(*at))
        .map(|(_, cause)| cause)
        .collect()
}
