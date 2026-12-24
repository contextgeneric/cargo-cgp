//! The sentences and the codes of causes in a context's wiring.

use cargo_cgp_wiring::{MissingDispatchEntry, MissingWiring, MissingWiringFix};

use super::support::{Leaf, dependency_tree_leaf};

// Property: a missing component and a missing entry of a table have the sentences and the codes
//   that the error-code catalog's `CGP-E113` and `CGP-E114` give them.
#[test]
fn a_missing_entry_has_its_sentence_and_its_code() {
    assert_eq!(
        dependency_tree_leaf(&Leaf::MissingWiring(MissingWiring {
            component: "BarProviderComponent".to_owned(),
            owner: "App".to_owned(),
            fix: MissingWiringFix::default(),
        })),
        "[CGP-E113] missing wiring for `BarProviderComponent` on `App`"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "Tagged<Bytes>".to_owned(),
            table: "SinkHandlers".to_owned(),
        })),
        "[CGP-E114] missing entry for `Tagged<Bytes>` in provider `SinkHandlers`"
    );
}
