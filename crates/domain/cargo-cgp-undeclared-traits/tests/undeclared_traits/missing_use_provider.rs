//! Tests for the wording of an inner provider that a higher-order provider never imported
//! (`[CGP-E031]`).

use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};
use cargo_cgp_undeclared_traits::{
    HelpMissingUseProvider, MissingUseProvider, PlanMissingUseProvider,
};

#[test]
fn inner_provider_not_imported() {
    let missing = MissingUseProvider {
        inner: "InnerCalculator".to_owned(),
        provider_trait: Some("AreaCalculator".to_owned()),
        unresolved: Vec::new(),
    };
    assert_eq!(
        PlanMissingUseProvider::plan_class(&(), &missing).header,
        "[CGP-E031] the inner provider `InnerCalculator` is used but not imported",
    );
    assert_eq!(
        HelpMissingUseProvider::class_helps(&(), &missing),
        ["import it with `#[use_provider(InnerCalculator: AreaCalculator)]`"],
    );
}

#[test]
fn a_generic_component_is_imported_with_its_parameters() {
    let missing = MissingUseProvider {
        inner: "Inner".to_owned(),
        provider_trait: Some("AreaCalculator<Shape>".to_owned()),
        unresolved: Vec::new(),
    };
    assert_eq!(
        HelpMissingUseProvider::class_helps(&(), &missing),
        ["import it with `#[use_provider(Inner: AreaCalculator<Shape>)]`"],
    );
    let unresolved = MissingUseProvider {
        inner: "Inner".to_owned(),
        provider_trait: Some("AreaCalculator<Shape>".to_owned()),
        unresolved: vec!["Shape".to_owned()],
    };
    assert_eq!(
        HelpMissingUseProvider::class_helps(&(), &unresolved),
        [
            "import it with `#[use_provider(Inner: AreaCalculator<Shape>)]`, with the type the \
             call uses in place of `Shape`"
        ],
    );
    let several = MissingUseProvider {
        inner: "Inner".to_owned(),
        provider_trait: Some("Combiner<A, B>".to_owned()),
        unresolved: vec!["A".to_owned(), "B".to_owned()],
    };
    assert_eq!(
        HelpMissingUseProvider::class_helps(&(), &several),
        [
            "import it with `#[use_provider(Inner: Combiner<A, B>)]`, with the types the call uses \
             in place of `A` and `B`"
        ],
    );
}

#[test]
fn an_inner_provider_whose_bound_cannot_be_written_gets_no_help() {
    let missing = MissingUseProvider {
        inner: "Inner".to_owned(),
        provider_trait: None,
        unresolved: Vec::new(),
    };
    assert!(HelpMissingUseProvider::class_helps(&(), &missing).is_empty());
}
