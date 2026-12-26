//! The causes that the state of a builder is, over a program given as lists.

use cargo_cgp_data::{
    CanNameDataCause as _, CanNameUnknownField as _, CanNameUnsetRead as _, DataLeaf,
    FieldAlreadySet, FieldNotOptional, FieldSteps, FieldsAreOptional, FieldsNotSet, NeededState,
    StepsFix, SuggestedCall,
};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_partial::Marker::{self, Nothing, Optional, Other, Present, Void};
use cargo_cgp_partial::PartialKind::{Builder, Extractor};

use super::fact_cx::TestTy::{self, Index, Named, Partial, State, Symbol};
use super::fact_cx::{TestFactCx, bound, mismatch};

/// The builder of `App`.
const BUILDER: TestTy = Partial(Builder, "App");

/// Every state of a field.
const STATES: [Marker; 5] = [Present, Nothing, Void, Optional, Other];

/// A program where a builder of `App` holds `name` in the state `state`, with a step that sets it.
fn program(state: Marker) -> TestFactCx {
    TestFactCx {
        members: vec![("name", state)],
        steps: vec![("App", "name", "build_name")],
        holding: vec!["ToOptional"],
        ..TestFactCx::default()
    }
}

/// The steps for the fields of `App`, before the call `before`.
fn steps(fields: &[(&str, &[&str])], before: Option<&str>) -> StepsFix {
    let fields = fields.iter().map(|(field, steps)| FieldSteps {
        field: (*field).to_owned(),
        steps: steps.iter().map(|&step| step.to_owned()).collect(),
    });
    StepsFix {
        fields: fields.collect(),
        before: before.map(str::to_owned),
    }
}

/// The cause of an update of the field `tag` of `owner`, whose associated type `assoc` has to be
/// `expected`.
fn update(
    cx: &TestFactCx,
    owner: TestTy,
    tag: TestTy,
    assoc: &'static str,
    expected: TestTy,
) -> Option<DataLeaf> {
    let update = bound(owner, "UpdateField", tag);
    cx.data_cause(update, None, Some(&mismatch(update, assoc, expected)))
}

// Property: the postcondition of `field_state_cause`, over every pair of a required state and a
//   found one.
#[test]
fn the_two_states_of_a_field_decide_the_cause() {
    let name = "name".to_owned();
    let owner = "App".to_owned();
    let one_step = steps(&[("name", &["build_name"])], None);
    for required in STATES {
        for found in STATES {
            let expected = match (required, found) {
                (Nothing, Present) => Some(DataLeaf::FieldAlreadySet(FieldAlreadySet {
                    name: name.clone(),
                    owner: owner.clone(),
                    steps: one_step.clone(),
                })),
                (Present, Nothing) => Some(DataLeaf::FieldsNotSet(FieldsNotSet {
                    names: vec![name.clone()],
                    owner: owner.clone(),
                    steps: one_step.clone(),
                })),
                (Optional, Nothing | Present) => {
                    Some(DataLeaf::FieldNotOptional(FieldNotOptional {
                        name: name.clone(),
                        owner: owner.clone(),
                        convert: Some(SuggestedCall {
                            method: "to_optional".to_owned(),
                            replaces: None,
                            trait_path: Some("cgp::ToOptional".to_owned()),
                        }),
                    }))
                }
                (Nothing | Present, Optional) => {
                    let needed = match required {
                        Nothing => NeededState::Unset,
                        _ => NeededState::Set,
                    };
                    Some(DataLeaf::FieldsAreOptional(FieldsAreOptional {
                        names: vec![name.clone()],
                        owner: owner.clone(),
                        needed,
                    }))
                }
                _ => None,
            };
            let cause = update(
                &program(found),
                BUILDER,
                Symbol("name"),
                "Mapper",
                State(required),
            );
            assert_eq!(cause, expected, "{required:?} is required of {found:?}");
        }
    }
}

// Property: the conversion to an optional builder is named only where the builder takes it.
#[test]
fn a_conversion_that_does_not_hold_is_left_out() {
    let mut cx = program(Nothing);
    cx.holding.clear();
    let cause = update(&cx, BUILDER, Symbol("name"), "Mapper", State(Optional));
    let Some(DataLeaf::FieldNotOptional(cause)) = cause else {
        panic!("the field is not optional: {cause:?}");
    };
    assert_eq!(cause.convert, None);
}

// Property: an update has no cause here on a type that is no builder, for a tag that names no
//   field of the struct, for another associated type, and for a type that is no state.
#[test]
fn an_update_without_two_states_is_passed_on() {
    let cx = program(Nothing);
    let name = Symbol("name");
    for (owner, tag, assoc, expected) in [
        (Named("App"), name, "Mapper", State(Present)),
        (Partial(Extractor, "App"), name, "Mapper", State(Present)),
        (BUILDER, Named("u8"), "Mapper", State(Present)),
        (BUILDER, Symbol("port"), "Mapper", State(Present)),
        (BUILDER, name, "Value", State(Present)),
        (BUILDER, name, "Mapper", Named("u8")),
    ] {
        let found = update(&cx, owner, tag, assoc, expected);
        assert_eq!(found, None, "{tag:?} of {owner:?}, by `{assoc}`");
    }
    let unmet = bound(BUILDER, "UpdateField", name);
    assert_eq!(cx.data_cause(unmet, None, None), None);
}

// Property: the postcondition of `unknown_field`. The name of a tuple's field is its position.
#[test]
fn an_update_or_a_read_of_a_field_that_the_struct_lacks_names_it() {
    let mut cx = program(Nothing);
    cx.similar = vec![("App", "nmae", "name")];
    let tags = [
        (Symbol("nmae"), "nmae", Some("name")),
        (Symbol("port"), "port", None),
        (Index(1), "1", None),
    ];
    for (tag, name, similar) in tags {
        let expected = Field {
            name: name.to_owned(),
            owner: "App".to_owned(),
            issue: FieldIssue::Missing,
            fix: FieldFix {
                similar: similar.map(str::to_owned),
                ..FieldFix::default()
            },
        };
        let read = bound(BUILDER, "HasField", tag);
        assert_eq!(cx.unknown_field(read), Some(expected.clone()));
        let update = bound(BUILDER, "UpdateField", tag);
        assert_eq!(cx.unknown_field(update), Some(expected));
        assert_eq!(cx.data_cause(update, None, None), None);
    }
    for (owner, trait_name, tag) in [
        (BUILDER, "UpdateField", Symbol("name")),
        (BUILDER, "UpdateField", Named("u8")),
        (Named("App"), "UpdateField", Symbol("port")),
        (Partial(Extractor, "App"), "UpdateField", Symbol("port")),
        (BUILDER, "ExtractField", Symbol("port")),
        (BUILDER, "Clone", Symbol("port")),
        (BUILDER, "HasField", Symbol("name")),
        (BUILDER, "HasField", Named("u8")),
        (Named("App"), "HasField", Symbol("port")),
        (Partial(Extractor, "App"), "HasField", Symbol("port")),
    ] {
        let other = bound(owner, trait_name, tag);
        assert_eq!(cx.unknown_field(other), None, "{other:?}");
    }
}

// Property: a finalize names every field that the builder does not hold in any form, in the order
//   of their declarations, each with its steps, and none has steps of another field. Without one,
//   it names every field that the builder holds as optional.
#[test]
fn a_finalize_names_the_fields_that_are_not_set() {
    let mut cx = program(Nothing);
    cx.members = vec![
        ("name", Nothing),
        ("port", Present),
        ("host", Optional),
        ("size", Other),
    ];
    let finalize = bound(BUILDER, "FinalizeBuild", BUILDER);
    let fields: &[(&str, &[&str])] = &[("name", &["build_name"]), ("size", &[])];
    let expected = DataLeaf::FieldsNotSet(FieldsNotSet {
        names: ["name", "size"].map(str::to_owned).to_vec(),
        owner: "App".to_owned(),
        steps: steps(fields, Some("finalize_build")),
    });
    assert_eq!(cx.data_cause(finalize, None, None), Some(expected));
    cx.members = vec![("name", Optional), ("port", Present), ("host", Optional)];
    let optional = DataLeaf::FieldsAreOptional(FieldsAreOptional {
        names: ["name", "host"].map(str::to_owned).to_vec(),
        owner: "App".to_owned(),
        needed: NeededState::Set,
    });
    assert_eq!(cx.data_cause(finalize, None, None), Some(optional));
    let set = program(Present);
    assert_eq!(set.data_cause(finalize, None, None), None);
    for owner in [Named("App"), Partial(Extractor, "App")] {
        let other = bound(owner, "FinalizeBuild", owner);
        assert_eq!(cx.data_cause(other, None, None), None, "{owner:?}");
    }
}

// Property: the read of a field on a builder is a field that is not set exactly when the builder
//   does not hold it in any form, with the steps that set it. One that it holds as optional has to
//   be set. A tuple's field is named by its position.
#[test]
fn a_read_of_a_field_that_is_not_set_names_it() {
    let read = bound(BUILDER, "HasField", Symbol("name"));
    for state in STATES {
        let expected = match state {
            Nothing => Some(DataLeaf::FieldsNotSet(FieldsNotSet {
                names: vec!["name".to_owned()],
                owner: "App".to_owned(),
                steps: steps(&[("name", &["build_name"])], None),
            })),
            Optional => Some(DataLeaf::FieldsAreOptional(FieldsAreOptional {
                names: vec!["name".to_owned()],
                owner: "App".to_owned(),
                needed: NeededState::Set,
            })),
            Present | Void | Other => None,
        };
        let found = program(state).unset_field_read(read);
        assert_eq!(found, expected, "a field that is {state:?}");
    }
    let mut cx = program(Present);
    cx.members.push(("1", Nothing));
    let expected = DataLeaf::FieldsNotSet(FieldsNotSet {
        names: vec!["1".to_owned()],
        owner: "App".to_owned(),
        steps: steps(&[("1", &[])], None),
    });
    let read = bound(BUILDER, "HasField", Index(1));
    assert_eq!(cx.unset_field_read(read), Some(expected));
}

// Property: a read has no cause here for a field that the struct lacks, for a tag that names none,
//   on a type that is no builder, and for another trait.
#[test]
fn another_read_is_passed_on() {
    let cx = program(Nothing);
    for (owner, trait_name, tag) in [
        (BUILDER, "HasField", Symbol("port")),
        (BUILDER, "HasField", Index(1)),
        (BUILDER, "HasField", Named("u8")),
        (Named("App"), "HasField", Symbol("name")),
        (Partial(Extractor, "App"), "HasField", Symbol("name")),
        (BUILDER, "HasFieldMut", Symbol("name")),
    ] {
        let read = bound(owner, trait_name, tag);
        assert_eq!(cx.unset_field_read(read), None, "{read:?}");
    }
}
