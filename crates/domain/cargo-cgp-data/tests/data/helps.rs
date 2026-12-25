//! The `help`s of the causes in extensible data.

use cargo_cgp_cause::{CanHelpCause as _, CanMergeCauses as _, CanOmitStepOfCauses as _};
use cargo_cgp_data::{
    FieldAlreadySet, FieldNotOptional, FieldSteps, FieldsNotSet, MissingVariant,
    PartialLacksDataTrait, StepsFix, SuggestedCall,
};
use cargo_cgp_partial::PartialKind;

use super::describe::{partial_lacks, unimplemented};
use super::support::{DomainCx, Leaf, fix_help_messages, one_path, trait_hop};

// Property: a data trait whose derive the crate cannot add gets no `help` (the error-code catalog's
//   `CGP-E123`).
#[test]
fn a_derive_that_cannot_be_added_gets_no_help() {
    // A type the crate does not define, or of a kind the derive does not accept, carries no derive.
    let causes = vec![one_path(
        unimplemented("Vec<u8>", "HasFields", None),
        vec![trait_hop("Describe", "Vec<u8>")],
    )];
    assert!(fix_help_messages(&causes).is_empty());
}

// Property: a missing variant with a similar variant on its enum gets the near-miss `help` (the
//   error-code catalog's `CGP-E120`).
#[test]
fn a_missing_variant_names_a_similar_one() {
    let causes = vec![one_path(
        Leaf::MissingVariant(MissingVariant {
            name: "circle".to_owned(),
            owner: "Shape".to_owned(),
            similar: Some("Circle".to_owned()),
        }),
        vec![],
    )];
    assert_eq!(
        fix_help_messages(&causes),
        vec!["a similar variant exists on `Shape`: `Circle`".to_owned()]
    );
}

// Property: a builder or extractor in the wrong place gets a `help` naming the method that holds
//   with its `use`, and none without one (the error-code catalog's `CGP-E125` and `CGP-E126`).
#[test]
fn a_method_help_names_the_call_and_its_import() {
    // The extractor takes `downcast_fields` in place of `downcast`, and the help writes the `use`
    // its trait needs, since the data traits are not in the prelude.
    let causes = vec![one_path(
        partial_lacks(PartialKind::Extractor, Some("downcast_fields")),
        vec![],
    )];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "call `downcast_fields` in place of `downcast` on an extractor, with \
             `use cgp::core::field::impls::CanDowncastFields;` in scope"
                .to_owned()
        ]
    );
    // A core builder converts to an optional one first.
    let causes = vec![one_path(
        Leaf::FieldNotOptional(FieldNotOptional {
            name: "foo".to_owned(),
            owner: "Context".to_owned(),
            convert: Some(SuggestedCall {
                method: "to_optional".to_owned(),
                replaces: None,
                trait_path: Some("cgp::extra::field::impls::ToOptional".to_owned()),
            }),
        }),
        vec![],
    )];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "call `to_optional` on the builder first to hold each field as optional, with \
             `use cgp::extra::field::impls::ToOptional;` in scope"
                .to_owned()
        ]
    );
    // Without a method that holds, the cause carries no help.
    let causes = vec![one_path(
        partial_lacks(PartialKind::Extractor, None),
        vec![],
    )];
    assert!(fix_help_messages(&causes).is_empty());
}

/// The steps that set each field of `fields`, needed before `before`.
fn steps(fields: &[(&str, &[&str])], before: Option<&str>) -> StepsFix {
    StepsFix {
        fields: fields
            .iter()
            .map(|(field, steps)| FieldSteps {
                field: (*field).to_owned(),
                steps: steps.iter().map(|step| (*step).to_owned()).collect(),
            })
            .collect(),
        before: before.map(str::to_owned),
    }
}

/// The fields of `App` in `names` not set, with the steps that set them.
fn not_set(names: &[&str], steps: StepsFix) -> Leaf {
    Leaf::FieldsNotSet(FieldsNotSet {
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        owner: "App".to_owned(),
        steps,
    })
}

/// The field `config` of `App` set twice, with the steps that set it.
fn set_twice(steps: StepsFix) -> Leaf {
    Leaf::FieldAlreadySet(FieldAlreadySet {
        name: "config".to_owned(),
        owner: "App".to_owned(),
        steps,
    })
}

// Property: for all unset fields, the `help` names each step that sets the field, to run first or
//   before the operation that needs it. A field that none of the steps sets gets none (the
//   error-code catalog's `CGP-E119`).
#[test]
fn an_unset_field_names_the_steps_that_set_it() {
    let cases: [(StepsFix, &[&str]); 5] = [
        (
            steps(&[("config", &["build_config"])], None),
            &["set `config` first, with `build_config`"],
        ),
        (
            steps(&[("config", &["build_config", "load_config"])], None),
            &["set `config` first, with `build_config` or `load_config`"],
        ),
        (
            steps(
                &[("config", &["build_config", "load_config", "build_storage"])],
                None,
            ),
            &["set `config` first, with `build_config`, `load_config`, or `build_storage`"],
        ),
        (
            steps(
                &[("config", &["build_config"]), ("database", &[])],
                Some("finalize_build"),
            ),
            &["set `config` before `finalize_build`, with `build_config`"],
        ),
        (steps(&[("config", &[])], None), &[]),
    ];
    for (fix, helps) in cases {
        let names: Vec<&str> = fix
            .fields
            .iter()
            .map(|field| field.field.as_str())
            .collect();
        let causes = vec![one_path(not_set(&names, fix.clone()), vec![])];
        assert_eq!(fix_help_messages(&causes), helps, "helps for {fix:?}");
    }
}

// Property: a field set twice gets a `help` naming its steps only when at least two steps set it.
//   One step beside a hand-written trait would name only that step (the error-code catalog's
//   `CGP-E118`).
#[test]
fn a_field_set_twice_names_its_steps_only_when_two_set_it() {
    let two = vec![one_path(
        set_twice(steps(
            &[("config", &["build_config", "build_other_config"])],
            None,
        )),
        vec![],
    )];
    assert_eq!(
        fix_help_messages(&two),
        ["remove one of the steps that set `config`: `build_config` or `build_other_config`"]
    );
    // The steps of another field, listed first, are not the steps of this one.
    let beside_another = vec![one_path(
        set_twice(steps(
            &[
                ("port", &["build_port", "load_port"]),
                ("config", &["build_config", "load_config"]),
            ],
            None,
        )),
        vec![],
    )];
    assert_eq!(
        fix_help_messages(&beside_another),
        ["remove one of the steps that set `config`: `build_config` or `load_config`"]
    );
    let one = vec![one_path(
        set_twice(steps(&[("config", &["build_config"])], None)),
        vec![],
    )];
    assert!(fix_help_messages(&one).is_empty());
}

// Property: for all causes, leaving out the step `s` removes `s` from every unset field's steps. It
//   leaves the steps of a field set twice unchanged (`CanOmitStep`'s doc).
#[test]
fn the_called_step_is_left_out_of_an_unset_fields_steps_only() {
    let mut causes = DomainCx.from_sub_chains([
        (
            not_set(
                &["config"],
                steps(
                    &[("config", &["build_default_config", "build_config"])],
                    None,
                ),
            ),
            vec![],
        ),
        (
            set_twice(steps(
                &[("config", &["build_default_config", "build_config"])],
                None,
            )),
            vec![],
        ),
    ]);
    DomainCx.omit_step_of_causes(&mut causes, "build_default_config");
    assert_eq!(
        fix_help_messages(&causes),
        [
            "set `config` first, with `build_config`",
            "remove one of the steps that set `config`: `build_default_config` or `build_config`",
        ]
    );
}

// Property: an unset field that two routes reach with different steps, or with one step needed
//   before different operations, keeps none of the step `help`s. A `help` naming one route's steps
//   would not fix the other (`CanReconcileCause`'s doc).
#[test]
fn routes_that_name_different_steps_keep_no_step_help() {
    let build = |before| steps(&[("config", &["build_config"])], before);
    let disagreeing = [
        (build(None), steps(&[("config", &["load_config"])], None)),
        (build(None), build(Some("finalize_build"))),
    ];
    for (first, second) in disagreeing {
        let case = format!("{first:?} and {second:?}");
        let causes = DomainCx.from_sub_chains([
            (
                not_set(&["config"], first),
                vec![trait_hop("BuildDatabase", "App")],
            ),
            (
                not_set(&["config"], second),
                vec![trait_hop("BuildCache", "App")],
            ),
        ]);
        assert_eq!(causes.len(), 1, "one cause reached by two routes");
        assert!(fix_help_messages(&causes).is_empty(), "helps for {case}");
    }
}

// Property (assumed from the code): a method that replaces no other gets no `help` on a partial
//   value, since the `help` names the call to replace.
#[test]
fn a_partial_value_gets_no_help_for_a_method_that_replaces_none() {
    let leaf = Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
        kind: PartialKind::Extractor,
        target: str::to_owned("Shape"),
        trait_name: str::to_owned("HasExtractor"),
        replacement: Some(SuggestedCall {
            method: str::to_owned("downcast_fields"),
            replaces: None,
            trait_path: None,
        }),
    });
    assert!(DomainCx.cause_helps(&leaf).is_empty());
}
