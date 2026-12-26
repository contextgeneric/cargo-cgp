//! The cause of an unmet obligation of extensible data, over the partial values that CGP's derives
//! generate.

use cargo_cgp_data::{
    DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldSteps, FieldsAreOptional,
    FieldsNotSet, MissingVariant, NeededState, PartialLacksDataTrait, StepsFix, SuggestedCall,
    VariantAlreadyExtracted, VariantTypeMismatch, VariantsNotExtracted,
};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_partial::PartialKind;

use crate::rustc_context::causes::{Unmet, cause_of};

/// `App` is a record with a step for each field, and `Shape` an enum, each with the types of its
/// partial values. `Empty`, `Named`, and `Full` are builders without a field, with the first, and
/// with both. `Loose` holds each field as optional, and `Mixed` the second alone. `Whole`, `Rest`,
/// and `Done` are extractors with both variants, with the second, and with none, and `Small` is one
/// of another enum. `Plain` and `Side` derive nothing.
const SHOP: &str = "use cgp::core::field::traits::{\n\
                    BuildField, ExtractField, HasBuilder, HasExtractor, IntoBuilder, UpdateField,\n\
                    };\n\
                    use cgp::core::field::impls::{IsNothing, IsOptional, IsPresent};\n\
                    use cgp::core::field::types::Index;\n\
                    use cgp::extra::field::impls::HasOptionalBuilder;\n\
                    #[derive(CgpData)]\n\
                    pub struct App { pub name: String, pub port: u8 }\n\
                    pub type Empty = <App as HasBuilder>::Builder;\n\
                    pub type Named = <Empty as BuildField<Symbol!(\"name\")>>::Output;\n\
                    pub type Full = <App as IntoBuilder>::Builder;\n\
                    pub type Loose = <App as HasOptionalBuilder>::Builder;\n\
                    pub type Mixed = <Loose as UpdateField<Symbol!(\"name\"), IsPresent>>::Output;\n\
                    #[cgp_fn]\n\
                    #[builder(name => build_name)]\n\
                    pub fn default_name(&self) -> String { String::new() }\n\
                    #[cgp_fn]\n\
                    #[builder(port => build_port)]\n\
                    pub fn default_port(&self) -> u8 { 1 }\n\
                    #[derive(CgpData)]\n\
                    pub struct Pair(pub u8, pub u16);\n\
                    pub type Started = <Pair as HasBuilder>::Builder;\n\
                    #[derive(CgpData)]\n\
                    pub enum Shape { Circle(u8), Square(String) }\n\
                    pub type Whole = <Shape as HasExtractor>::Extractor;\n\
                    pub type Rest = <Whole as ExtractField<Symbol!(\"Circle\")>>::Remainder;\n\
                    pub type Done = <Rest as ExtractField<Symbol!(\"Square\")>>::Remainder;\n\
                    #[derive(CgpData)]\n\
                    pub enum Round { Circle(u8) }\n\
                    pub type Small = <Round as HasExtractor>::Extractor;\n\
                    #[derive(CgpData)]\n\
                    pub enum Other { Circle(String) }\n\
                    pub struct Plain { pub name: String }\n\
                    pub enum Side { Left(u8) }";

/// The cause of `unmet` in the shop.
fn cause(unmet: Unmet<'_>) -> Option<Leaf> {
    cause_of(SHOP, unmet)
}

/// The steps that a `help` names for each of `fields`, before the call `before`.
fn steps(fields: &[(&str, &str)], before: Option<&str>) -> StepsFix {
    StepsFix {
        fields: fields
            .iter()
            .map(|&(field, step)| FieldSteps {
                field: field.to_owned(),
                steps: vec![step.to_owned()],
            })
            .collect(),
        before: before.map(str::to_owned),
    }
}

/// The cause that the fields of `App` that `fields` lists, each with its step, are not set.
fn not_set(fields: &[(&str, &str)], before: Option<&str>) -> Option<Leaf> {
    Some(Leaf::FieldsNotSet(FieldsNotSet {
        names: fields.iter().map(|(name, _)| (*name).to_owned()).collect(),
        owner: "App".to_owned(),
        steps: steps(fields, before),
    }))
}

// Property: an update of a field that the struct lacks is a missing field, whose fix names a
//   similar one and confirms nothing.
#[test]
fn an_update_of_an_unknown_field_is_a_missing_field() {
    for (name, similar) in [("nmae", Some("name")), ("colour", None)] {
        let types = format!("Empty, Symbol!(\"{name}\"), IsPresent");
        let expected = Leaf::Field(Field {
            name: name.to_owned(),
            owner: "App".to_owned(),
            issue: FieldIssue::Missing,
            fix: FieldFix {
                similar: similar.map(str::to_owned),
                ..FieldFix::default()
            },
        });
        let found = cause(Unmet::bound("UpdateField", &types));
        assert_eq!(found, Some(expected), "`{name}`");
    }
}

/// The cause of an update of the field `name` on `builder`, which has to find it as `state`.
fn update(builder: &str, name: &str, state: &str) -> Option<Leaf> {
    let types = format!("{builder}, Symbol!(\"{name}\"), IsPresent");
    cause(Unmet::bound("UpdateField", &types).giving("Mapper", state))
}

/// The cause that the field `name` of `App` is not held as optional.
fn not_optional(name: &str, converts: bool) -> Option<Leaf> {
    Some(Leaf::FieldNotOptional(FieldNotOptional {
        name: name.to_owned(),
        owner: "App".to_owned(),
        convert: converts.then(|| SuggestedCall {
            method: "to_optional".to_owned(),
            replaces: None,
            trait_path: Some("cgp::extra::field::impls::ToOptional".to_owned()),
        }),
    }))
}

// Property: an update that finds the field in another state than it needs names that state, with
//   the steps that set the field or the conversion to an optional builder.
#[test]
fn an_update_names_the_state_of_the_field() {
    let name = [("name", "build_name")];
    let set = Leaf::FieldAlreadySet(FieldAlreadySet {
        name: "name".to_owned(),
        owner: "App".to_owned(),
        steps: steps(&name, None),
    });
    assert_eq!(update("Named", "name", "IsNothing"), Some(set));
    assert_eq!(update("Empty", "name", "IsPresent"), not_set(&name, None));
    let plain = not_optional("name", true);
    assert_eq!(update("Empty", "name", "IsOptional"), plain);
    assert_eq!(update("Named", "name", "IsOptional"), plain);
    for (state, needed) in [
        ("IsNothing", NeededState::Unset),
        ("IsPresent", NeededState::Set),
    ] {
        let optional = Leaf::FieldsAreOptional(FieldsAreOptional {
            names: vec!["name".to_owned()],
            owner: "App".to_owned(),
            needed,
        });
        assert_eq!(update("Loose", "name", state), Some(optional), "`{state}`");
    }
}

// Property: the conversion to an optional builder is named only where the builder takes it, which
//   one that holds a field as optional already does not.
#[test]
fn a_builder_that_cannot_be_converted_gets_no_conversion() {
    let expected = not_optional("name", false);
    assert_eq!(update("Mixed", "name", "IsOptional"), expected);
}

// Property: a tuple field is named by its position.
#[test]
fn an_update_names_a_position() {
    let unmet = Unmet::bound("UpdateField", "Started, Index<1>, IsPresent");
    let Some(Leaf::FieldsNotSet(cause)) = cause(unmet.giving("Mapper", "IsPresent")) else {
        panic!("the field is not set");
    };
    assert_eq!(
        (cause.names, cause.owner),
        (vec!["1".to_owned()], "Pair".to_owned())
    );
}

/// Check that no cause of extensible data is named, so that the classifier goes on to `next`.
fn check_passed(unmet: Unmet<'_>, next: fn(&Leaf) -> bool) {
    let found = cause(unmet);
    assert!(
        found.as_ref().is_some_and(next),
        "{:?}: {found:?}",
        unmet.bound
    );
}

/// Whether the cause is an ordinary bound.
fn is_bound(leaf: &Leaf) -> bool {
    matches!(leaf, Leaf::Bound(_))
}

/// Whether the cause is an associated type of another type.
fn is_assoc_type(leaf: &Leaf) -> bool {
    matches!(leaf, Leaf::AssocTypeMismatch(_))
}

// Property: an update states no cause of its own on a type that is no builder, for a tag that names
//   no field, for a field that is there, or for a mismatch that the state does not explain.
#[test]
fn an_update_that_the_state_does_not_explain_is_passed_on() {
    for types in [
        "App, Symbol!(\"name\"), IsPresent",
        "Whole, Symbol!(\"Circle\"), IsPresent",
        "Empty, u8, IsPresent",
        "Empty, Symbol!(\"name\"), IsPresent",
    ] {
        check_passed(Unmet::bound("UpdateField", types), is_bound);
    }
    let on_name = Unmet::bound("UpdateField", "Empty, Symbol!(\"name\"), IsPresent");
    check_passed(on_name.giving("Value", "u8"), is_assoc_type);
    check_passed(on_name.giving("Mapper", "IsNothing"), is_assoc_type);
    check_passed(on_name.giving("Mapper", "u8"), is_assoc_type);
    let unknown = Unmet::bound("UpdateField", "Empty, Symbol!(\"colour\"), IsPresent");
    check_passed(unknown.giving("Mapper", "IsPresent"), is_assoc_type);
}

// Property: a finalize names each field that the builder does not hold, in declaration order, and
//   the finalize itself as the call that needs them. Fields that it holds as optional have to be
//   set.
#[test]
fn a_finalize_names_every_field_that_is_not_set() {
    let both = [("name", "build_name"), ("port", "build_port")];
    let before = Some("finalize_build");
    for (builder, fields) in [("Empty", &both[..]), ("Named", &both[1..])] {
        let found = cause(Unmet::bound("FinalizeBuild", builder));
        assert_eq!(found, not_set(fields, before), "`{builder}`");
    }
    for (builder, names) in [("Loose", &["name", "port"][..]), ("Mixed", &["port"])] {
        let expected = Leaf::FieldsAreOptional(FieldsAreOptional {
            names: names.iter().map(|&name| name.to_owned()).collect(),
            owner: "App".to_owned(),
            needed: NeededState::Set,
        });
        let found = cause(Unmet::bound("FinalizeBuild", builder));
        assert_eq!(found, Some(expected), "`{builder}`");
    }
}

// Property: a finalize states no cause on a builder that holds every field, or on another type.
#[test]
fn a_finalize_without_an_unset_field_is_passed_on() {
    for types in ["Full", "App", "Whole"] {
        check_passed(Unmet::bound("FinalizeBuild", types), is_bound);
    }
}

// Property: a read of a field that a builder does not hold is a field that is not set, one that it
//   holds as optional has to be set, and one that the struct lacks is missing on the struct, with a
//   similar one.
#[test]
fn a_read_names_the_state_of_the_field() {
    let read = |types: &str| cause(Unmet::bound("HasField", types));
    let unset = read("Empty, Symbol!(\"name\")");
    assert_eq!(unset, not_set(&[("name", "build_name")], None));
    let optional = Leaf::FieldsAreOptional(FieldsAreOptional {
        names: vec!["name".to_owned()],
        owner: "App".to_owned(),
        needed: NeededState::Set,
    });
    assert_eq!(read("Loose, Symbol!(\"name\")"), Some(optional));
    let missing = Leaf::Field(Field {
        name: "nmae".to_owned(),
        owner: "App".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            similar: Some("name".to_owned()),
            ..FieldFix::default()
        },
    });
    assert_eq!(read("Named, Symbol!(\"nmae\")"), Some(missing));
}

// Concern: a read of a field that a builder holds can be asked about too.
// Handled: the state explains nothing there, so the field is judged on the builder's own type.
#[test]
fn a_read_of_a_held_field_is_judged_on_the_builder() {
    let found = cause(Unmet::bound("HasField", "Named, Symbol!(\"name\")"));
    let Some(Leaf::Field(field)) = found else {
        panic!("{found:?}");
    };
    assert_eq!(field.issue, FieldIssue::Present);
    assert!(field.owner.starts_with("__PartialApp"), "{}", field.owner);
}

// Property: a field of another type on a builder that holds it is named on the struct.
#[test]
fn a_held_field_of_another_type_is_named_on_the_struct() {
    let unmet = Unmet::bound("HasField", "Named, Symbol!(\"name\")").giving("Value", "u8");
    let Some(Leaf::FieldTypeMismatch(cause)) = cause(unmet) else {
        panic!("the field has another type");
    };
    assert_eq!(
        (cause.owner.as_str(), cause.actual.as_str()),
        ("App", "String")
    );
}

/// The cause that `owner` lacks the variant `name`.
fn no_variant(name: &str, owner: &str, similar: Option<&str>) -> Option<Leaf> {
    Some(Leaf::MissingVariant(MissingVariant {
        name: name.to_owned(),
        owner: owner.to_owned(),
        similar: similar.map(str::to_owned),
    }))
}

// Property: an extraction names a variant that the enum lacks, with a similar one, or one that was
//   extracted before.
#[test]
fn an_extraction_names_its_variant() {
    let extract = |types: &str| cause(Unmet::bound("ExtractField", types));
    let slip = no_variant("circle", "Shape", Some("Circle"));
    assert_eq!(extract("Whole, Symbol!(\"circle\")"), slip);
    let unknown = no_variant("Triangle", "Shape", None);
    assert_eq!(extract("Rest, Symbol!(\"Triangle\")"), unknown);
    let twice = Leaf::VariantAlreadyExtracted(VariantAlreadyExtracted {
        name: "Circle".to_owned(),
        owner: "Shape".to_owned(),
    });
    assert_eq!(extract("Rest, Symbol!(\"Circle\")"), Some(twice));
}

// Property: an extraction states no cause of a variant that is there, on a type that is no
//   extractor, for a tag that names none, or for a mismatch.
#[test]
fn an_extraction_that_the_state_does_not_explain_is_passed_on() {
    for types in [
        "Whole, Symbol!(\"Circle\")",
        "Empty, Symbol!(\"name\")",
        "Shape, Symbol!(\"Circle\")",
        "Whole, u8",
    ] {
        check_passed(Unmet::bound("ExtractField", types), is_bound);
    }
    let unmet = Unmet::bound("ExtractField", "Whole, Symbol!(\"circle\")");
    check_passed(unmet.giving("Value", "u8"), is_assoc_type);
}

// Property: a finalized extraction names each variant that is left, in declaration order.
#[test]
fn a_finalized_extraction_names_the_variants_that_are_left() {
    for (extractor, names) in [("Whole", &["Circle", "Square"][..]), ("Rest", &["Square"])] {
        let expected = Leaf::VariantsNotExtracted(VariantsNotExtracted {
            names: names.iter().map(|&name| name.to_owned()).collect(),
            owner: "Shape".to_owned(),
        });
        let found = cause(Unmet::bound("FinalizeExtract", extractor));
        assert_eq!(found, Some(expected), "`{extractor}`");
    }
}

// Property: a finalized extraction states no cause without a variant that is left, or on another
//   type.
#[test]
fn a_finalized_extraction_without_a_variant_is_passed_on() {
    for types in ["Done", "Empty", "Shape"] {
        check_passed(Unmet::bound("FinalizeExtract", types), is_bound);
    }
}

// Property: a variant built with a payload of another type names both types, and `_` for a variant
//   that the enum lacks.
#[test]
fn a_built_variant_of_another_type_names_both() {
    for (variant, actual) in [("Circle", "u8"), ("Oval", "_")] {
        let types = format!("Shape, Symbol!(\"{variant}\")");
        let expected = Leaf::VariantTypeMismatch(VariantTypeMismatch {
            name: variant.to_owned(),
            owner: "Shape".to_owned(),
            expected: "u64".to_owned(),
            actual: actual.to_owned(),
        });
        let found = cause(Unmet::bound("FromVariant", &types).giving("Value", "u64"));
        assert_eq!(found, Some(expected), "`{variant}`");
    }
}

/// The cause that `owner` lacks the data trait `name`, which `derive` would give it.
fn no_trait(owner: &str, name: &str, derive: Option<&str>) -> Option<Leaf> {
    Some(Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
        owner: owner.to_owned(),
        trait_name: name.to_owned(),
        derive: derive.map(str::to_owned),
    }))
}

// Property: a variant that an enum with the derive lacks is missing, and an enum without the derive
//   lacks the trait.
#[test]
fn a_built_variant_is_missing_or_its_derive_is() {
    let build = |types: &str| cause(Unmet::bound("FromVariant", types));
    let slip = no_variant("circle", "Shape", Some("Circle"));
    assert_eq!(build("Shape, Symbol!(\"circle\")"), slip);
    let underived = no_trait("Side", "FromVariant", Some("FromVariant"));
    assert_eq!(build("Side, Symbol!(\"Left\")"), underived);
    let record = no_trait("Plain", "FromVariant", None);
    assert_eq!(build("Plain, Symbol!(\"name\")"), record);
    check_passed(Unmet::bound("FromVariant", "Shape, u8"), is_bound);
}

// Property: a type without a data trait gets the derive only where the crate can add it: to its own
//   struct for a builder, to its own enum for an extractor, and to either for the field list.
#[test]
fn a_missing_data_trait_gets_the_derive_that_applies() {
    for (owner, name, derive) in [
        ("Plain", "HasFields", Some("HasFields")),
        ("Side", "HasFields", Some("HasFields")),
        ("Plain", "HasBuilder", Some("BuildField")),
        ("Side", "HasBuilder", None),
        ("Side", "HasExtractor", Some("ExtractField")),
        ("Plain", "HasExtractor", None),
        ("Vec<u8>", "HasFields", None),
        ("u8", "HasFields", None),
    ] {
        let found = cause(Unmet::bound(name, owner));
        assert_eq!(
            found,
            no_trait(owner, name, derive),
            "`{name}` of `{owner}`"
        );
    }
}

/// The cause that a partial value of `kind` was given where `target` belongs, to a call that has to
/// be another when `replaced` holds.
fn partial(kind: PartialKind, target: &str, name: &str, replaced: bool) -> Option<Leaf> {
    Some(Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
        kind,
        target: target.to_owned(),
        trait_name: name.to_owned(),
        replacement: replaced.then(|| SuggestedCall {
            method: "downcast_fields".to_owned(),
            replaces: Some("downcast".to_owned()),
            trait_path: Some("cgp::core::field::impls::CanDowncastFields".to_owned()),
        }),
    }))
}

// Property: a partial value without a data trait is named as a builder or an extractor, a variant
//   built of one included, without another call.
#[test]
fn a_partial_value_lacks_a_data_trait() {
    for (types, name, expected) in [
        ("Empty", "HasFields", (PartialKind::Builder, "App")),
        ("Whole", "HasExtractor", (PartialKind::Extractor, "Shape")),
        (
            "Whole, Symbol!(\"Circle\")",
            "FromVariant",
            (PartialKind::Extractor, "Shape"),
        ),
    ] {
        let (kind, target) = expected;
        let found = cause(Unmet::bound(name, types));
        assert_eq!(
            found,
            partial(kind, target, name, false),
            "`{name}` of `{types}`"
        );
    }
}

// Property: a downcast on an extractor gets the call that takes an extractor, where that call would
//   hold. Any other obligation above, one on another value included, gets none.
#[test]
fn a_downcast_on_an_extractor_gets_the_call_for_one() {
    for (above, types, replaced) in [
        ("CanDowncast", "Whole, Round", true),
        ("CanDowncast", "Whole, Other", false),
        ("CanDowncast", "Small, Round", false),
        ("CanUpcast", "Whole, Round", false),
    ] {
        let unmet = Unmet::bound("HasExtractor", "Whole").below(above, types);
        let expected = partial(PartialKind::Extractor, "Shape", "HasExtractor", replaced);
        assert_eq!(cause(unmet), expected, "below `{above}` for `{types}`");
    }
    // The downcast on the other value holds with the other call, so only the value rules it out.
    let unmet = Unmet::bound("HasExtractor", "Small").below("CanDowncast", "Small, Round");
    let expected = partial(PartialKind::Extractor, "Round", "HasExtractor", true);
    assert_eq!(cause(unmet), expected, "on the value itself");
}

// Property: an associated type of a data trait that is met is no missing trait.
#[test]
fn a_mismatch_of_a_data_trait_is_passed_on() {
    let unmet = Unmet::bound("HasFields", "App").giving("Fields", "u8");
    check_passed(unmet, is_assoc_type);
    let unmet = Unmet::bound("HasBuilder", "Empty").giving("Builder", "u8");
    check_passed(unmet, is_assoc_type);
}

// Property: an operation that no derive implements states no cause of its own.
#[test]
fn an_operation_without_a_derive_is_passed_on() {
    check_passed(Unmet::bound("CanUpcast", "Shape, Round"), is_bound);
}
