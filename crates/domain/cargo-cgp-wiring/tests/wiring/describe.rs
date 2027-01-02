//! The sentences and the codes of causes in a context's wiring.

use cargo_cgp_wiring::{
    MissingDispatchEntry, MissingRedirectWiring, MissingRedirectWiringFix, MissingWiring,
    MissingWiringFix, UnboundType,
};

use super::support::{Leaf, dependency_tree_leaf};

// Property: a missing component and a missing entry of a table have the sentences and the codes
//   that the error-code catalog's `CGP-E113` and `CGP-E114` give them.
#[test]
fn a_missing_entry_has_its_sentence_and_its_code() {
    assert_eq!(
        dependency_tree_leaf(&Leaf::MissingWiring(MissingWiring {
            component: "BarProviderComponent".to_owned(),
            owner: "App".to_owned(),
            abstract_type: None,
            fix: MissingWiringFix::default(),
        })),
        "[CGP-E113] missing wiring for `BarProviderComponent` on `App`"
    );
    assert_eq!(
        dependency_tree_leaf(&Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "Tagged<Bytes>".to_owned(),
            table: "SinkHandlers".to_owned(),
            abstract_type: None,
        })),
        "[CGP-E114] missing entry for `Tagged<Bytes>` in provider `SinkHandlers`"
    );
}

// Property: an abstract type that a table does not bind is stated by its name and its trait, with
//   the code of the missing entry that it is.
#[test]
fn an_unbound_type_is_stated_by_its_name_and_its_trait() {
    let abstract_type = Some(UnboundType {
        name: "Scalar".to_owned(),
        trait_name: "HasScalarType".to_owned(),
    });
    let on_app = "[CGP-E113] the abstract type `Scalar` of `HasScalarType` is not bound on `App`";
    let in_types =
        "[CGP-E114] the abstract type `Scalar` of `HasScalarType` is not bound in provider `Types`";
    let component = Leaf::MissingWiring(MissingWiring {
        component: "ScalarTypeProviderComponent".to_owned(),
        owner: "App".to_owned(),
        abstract_type: abstract_type.clone(),
        fix: MissingWiringFix::default(),
    });
    let path = Leaf::MissingRedirectWiring(MissingRedirectWiring {
        path: "@app.ScalarTypeProviderComponent".to_owned(),
        context: "App".to_owned(),
        abstract_type: abstract_type.clone(),
        fix: MissingRedirectWiringFix::default(),
    });
    let entry = Leaf::MissingDispatchEntry(MissingDispatchEntry {
        key: "ScalarTypeProviderComponent".to_owned(),
        table: "Types".to_owned(),
        abstract_type,
    });
    for (leaf, sentence) in [(component, on_app), (path, on_app), (entry, in_types)] {
        assert_eq!(dependency_tree_leaf(&leaf), sentence);
    }
}
