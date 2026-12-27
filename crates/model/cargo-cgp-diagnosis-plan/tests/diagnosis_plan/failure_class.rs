//! The class sentence and code of a resolved failure.

use cargo_cgp_diagnosis_plan::ConsumerHeader as _;
use cargo_cgp_fields::FieldIssue;
use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, Resolved, ResolvedClass, WrapperFailure,
};
use cargo_cgp_partial::{PartialKind, PartialValue};

use super::support::{Cause, ChainNode, LeafCx, causes_of, field_leaf};

/// The class headline of a resolved failure, on the shipped wordings.
fn consumer_header(resolved: &Resolved) -> String {
    LeafCx.consumer_header(resolved)
}

/// A missing field, which a class sentence never names.
fn missing_field_cause() -> Cause {
    let leaf = field_leaf("height", "Rectangle", FieldIssue::Missing);
    Cause {
        paths: vec![vec![ChainNode::Leaf(leaf.clone())]],
        leaf,
    }
}

/// CGP consumer traits failing on the context itself.
fn cgp_resolved(context: &str, consumers: &[&str], causes: Vec<Cause>) -> Resolved {
    Resolved {
        growing: None,
        context: context.to_owned(),
        consumers: consumers.iter().map(|c| (*c).to_owned()).collect(),
        class: ResolvedClass::Consumer(ConsumerFailure),
        subject_is_context: true,
        causes: causes_of(causes),
    }
}

// Property: a failure across several consumer traits names them all with the plural verb (the
//   error-code catalog's `CGP-E001`).
#[test]
fn consumer_header_pluralizes_across_components() {
    let resolved = cgp_resolved("App", &["CanFoo", "CanBar"], vec![missing_field_cause()]);
    assert_eq!(
        consumer_header(&resolved),
        "[CGP-E001] the consumer traits `CanFoo` and `CanBar` are not implemented for context `App`"
    );
}

// Property: the wrapper class names the trait the program wrote, not a consumer trait (the
//   error-code catalog's `CGP-E003`).
#[test]
fn wrapper_header_reads_the_trait_not_the_consumer_trait() {
    // A hand-written wrapper trait (not a CGP consumer) fails through a traced CGP dependency: the
    // header reads "the trait" with the `CGP-E003` code, not "the consumer trait".
    let resolved = Resolved {
        growing: None,
        context: "MockApp".to_owned(),
        consumers: vec!["CanHandleApiSend<QueryBalanceApi>".to_owned()],
        class: ResolvedClass::Wrapper(WrapperFailure),
        subject_is_context: true,
        causes: causes_of([missing_field_cause()]),
    };
    assert_eq!(
        consumer_header(&resolved),
        "[CGP-E003] the trait `CanHandleApiSend<QueryBalanceApi>` is not implemented for context `MockApp`"
    );
}

// Property: a wrapper failure on a type without wiring names it plainly, never as a context (the
//   error-code catalog's `CGP-E003`).
#[test]
fn wrapper_header_names_a_foreign_subject_plainly() {
    // A routing wrapper implemented on a *foreign* type holding the context
    // (`Router<Arc<MockApp>>`) is named plainly, never mislabelled a "context", while the traced
    // cause on the real context follows in the dependency tree.
    let resolved = Resolved {
        growing: None,
        context: "Router<Arc<MockApp>>".to_owned(),
        consumers: vec!["CanAddApiRoutes".to_owned()],
        class: ResolvedClass::Wrapper(WrapperFailure),
        subject_is_context: false,
        causes: causes_of([missing_field_cause()]),
    };
    assert_eq!(
        consumer_header(&resolved),
        "[CGP-E003] the trait `CanAddApiRoutes` is not implemented for `Router<Arc<MockApp>>`"
    );
}

/// A `Resolved` for a call to the builder steps `steps`, on the builder `value` or, for `None`, on
/// the context type `App` that an initializer runs on.
fn builder_step_resolved(steps: &[&str], value: Option<PartialValue>) -> Resolved {
    Resolved {
        growing: None,
        context: "App".to_owned(),
        consumers: steps.iter().map(|step| (*step).to_owned()).collect(),
        class: ResolvedClass::BuilderStep(BuilderStepFailure { value }),
        subject_is_context: true,
        causes: Default::default(),
    }
}

// Property: for all builder-step classes, the class header is `CGP-E051`, and its sentence names
//   each step and its value: the builder in words, or the initializer's context type plainly (the
//   error-code catalog's `CGP-E051`).
#[test]
fn a_builder_step_names_the_value_it_cannot_run_on() {
    let empty_builder = PartialValue {
        kind: PartialKind::Builder,
        target: "App".to_owned(),
        marked: Vec::new(),
        optional: Vec::new(),
    };
    let cases = [
        (
            builder_step_resolved(&["BuildDatabase"], Some(empty_builder.clone())),
            "[CGP-E051] the builder step `BuildDatabase` cannot run on the builder of `App` with \
             no field set",
        ),
        (
            builder_step_resolved(&["InitConfig"], None),
            "[CGP-E051] the builder step `InitConfig` cannot run on `App`",
        ),
        (
            builder_step_resolved(&["BuildCache", "BuildDatabase"], Some(empty_builder)),
            "[CGP-E051] the builder steps `BuildCache` and `BuildDatabase` cannot run on the \
             builder of `App` with no field set",
        ),
    ];
    for (resolved, expected) in cases {
        assert_eq!(
            consumer_header(&resolved),
            expected,
            "header for {resolved:?}"
        );
    }
}
