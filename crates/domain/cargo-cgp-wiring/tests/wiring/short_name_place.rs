//! How a statement writes a short name, over every combination of the facts that decide it.

use cargo_cgp_wiring::{ShortNameFacts, ShortNamePlace, place_short_name};

const OWN: &str = "Scalar";
const RENAMED: &str = "Number";
const PATH: &str = "crate::types::scalar_type_provider::Scalar";

/// The lists of up to two of the names, in both orders.
const NAME_LISTS: [&[&str]; 5] = [&[], &[OWN], &[RENAMED], &[OWN, RENAMED], &[RENAMED, OWN]];

/// What a bare `name` in the statement stands for: a parameter of the table before any item.
fn means_short_name(facts: &ShortNameFacts, name: &str) -> bool {
    let has = |names: &[String]| names.iter().any(|known| known == name);
    !has(&facts.table_params) && has(&facts.names_in_scope)
}

// Property: for all facts, the statement gets what `place_short_name`'s postcondition says. A name
//   in scope means the short name there, and is the first that does. An import is given only where
//   it can bring in the own name, and a path only where it cannot.
#[test]
fn a_short_name_has_the_place_that_the_facts_allow() {
    let owned = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
    for names_in_scope in NAME_LISTS {
        for table_params in NAME_LISTS {
            for path in [None, Some(PATH)] {
                for is_name_taken in [false, true] {
                    let facts = ShortNameFacts {
                        own_name: OWN.to_owned(),
                        names_in_scope: owned(names_in_scope),
                        table_params: owned(table_params),
                        path: path.map(str::to_owned),
                        is_name_taken,
                    };
                    let usable = names_in_scope
                        .iter()
                        .find(|name| means_short_name(&facts, name));
                    let can_import = !is_name_taken && !table_params.contains(&OWN);
                    let expected = match (usable, path) {
                        (Some(&name), _) => ShortNamePlace::InScope(name.to_owned()),
                        (None, None) => ShortNamePlace::OutOfReach,
                        (None, Some(path)) if can_import => ShortNamePlace::Import {
                            name: OWN.to_owned(),
                            path: path.to_owned(),
                        },
                        (None, Some(path)) => ShortNamePlace::ByPath(path.to_owned()),
                    };
                    assert_eq!(place_short_name(facts.clone()), expected, "{facts:?}");
                }
            }
        }
    }
}
