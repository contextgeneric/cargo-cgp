//! The classes of a failed operation of extensible data, and the headline that states its causes.

use cargo_cgp_partial::{PartialKind, PartialValue};

use super::*;

/// A data-trait leaf `owner` lacks, with the derive a `help` names when one applies.
fn unimplemented(owner: &str, trait_name: &str, derive: Option<&str>) -> Leaf {
    Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
        owner: owner.to_owned(),
        trait_name: trait_name.to_owned(),
        derive: derive.map(str::to_owned),
    })
}

/// A `Resolved` for a call to one of CGP's data traits on `owner`, a type with no wiring.
fn data_resolved(owner: &str, trait_ref: &str, causes: Vec<Cause>) -> Resolved {
    Resolved {
        context: owner.to_owned(),
        consumers: vec![trait_ref.to_owned()],
        class: ResolvedClass::DataOperation(DataOperationFailure),
        subject_is_context: false,
        causes: causes_of(causes),
    }
}

// Property: data traits one type lacks merge into one headline and one `help` naming every derive
//   in one attribute (the error-code catalog's `CGP-E123`).
#[test]
fn data_traits_one_type_lacks_merge_into_one_headline_and_help() {
    // Two traits a derive would supply, both unmet on one enum: one headline names both, and one
    // help names both derives in one attribute.
    let causes = vec![
        one_path(
            unimplemented("Shape", "HasFields", Some("HasFields")),
            vec![trait_hop("HasArea", "Shape")],
        ),
        one_path(
            unimplemented("Shape", "HasExtractor", Some("ExtractField")),
            vec![trait_hop("HasArea", "Shape")],
        ),
    ];
    assert_eq!(
        merged_cause(&causes).as_deref(),
        Some("`Shape` does not implement `HasFields` and `HasExtractor`")
    );
    assert_eq!(
        fix_help_messages(&causes),
        vec!["add `#[derive(HasFields, ExtractField)]` to `Shape`".to_owned()]
    );
}

// Property: a call to a data trait takes the data class, with the cause as headline and the trait
//   named plainly in the class sentence (the error-code catalog's `CGP-E050`).
#[test]
fn a_call_to_a_data_trait_takes_the_data_class() {
    // A call to `upcast` resolved to a variant the target lacks: the block is `[CGP-E050]`, its
    // headline states the cause, and its class sentence names the trait plainly.
    let leaf = Leaf::MissingVariant(MissingVariant {
        name: "Bar".to_owned(),
        owner: "Big".to_owned(),
        similar: None,
    });
    let resolved = data_resolved(
        "Small",
        "CanUpcast<Big>",
        vec![one_path(leaf, vec![trait_hop("CanUpcast<Big>", "Small")])],
    );
    let plan = plan_resolved(
        DiagKind::MethodNotFound,
        Some("the trait bound `Big: FromVariant<Symbol!(\"Bar\")>` is not satisfied"),
        &resolved,
        &empty_names(),
    );
    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E050] missing variant `Bar` on `Big`")
    );
    assert_eq!(
        plan.class_header.as_deref(),
        Some("[CGP-E050] the trait `CanUpcast<Big>` is not implemented for `Small`")
    );
}

/// A `Resolved` for a call to the builder steps `steps`, on the builder `value` or, for `None`, on
/// the context type `App` that an initializer runs on.
fn builder_step_resolved(steps: &[&str], value: Option<PartialValue>) -> Resolved {
    Resolved {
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

// Property: a variant payload mismatch states itself as the headline under the anchor's class code,
//   and the note carries the chain alone (the error-code catalog's `CGP-E122`).
#[test]
fn a_variant_payload_mismatch_is_its_blocks_headline() {
    // An `E0271` traced to a variant's payload states the mismatch as its headline, under the
    // anchor's class code, and the note carries the chain alone.
    let leaf = Leaf::VariantTypeMismatch(VariantTypeMismatch {
        name: "Foo".to_owned(),
        owner: "FooBarBaz".to_owned(),
        expected: "u64".to_owned(),
        actual: "u32".to_owned(),
    });
    let resolved = data_resolved(
        "FooBar",
        "CanUpcast<FooBarBaz>",
        vec![one_path(
            leaf,
            vec![trait_hop("CanUpcast<FooBarBaz>", "FooBar")],
        )],
    );
    let plan = plan_resolved(DiagKind::TypeMismatch, None, &resolved, &empty_names());
    assert_eq!(
        plan.header.as_deref(),
        Some("[CGP-E050] variant `Foo` on `FooBarBaz` has type `u32`, but `u64` is required")
    );
    assert!(!notes(&plan)[0].contains("root cause:"));
}
