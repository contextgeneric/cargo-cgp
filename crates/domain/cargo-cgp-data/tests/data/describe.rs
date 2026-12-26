//! The sentence and the code of each cause in extensible data.

use cargo_cgp_data::{
    DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldsAreOptional, FieldsNotSet,
    MissingVariant, NeededState, PartialLacksDataTrait, StepsFix, SuggestedCall,
    VariantAlreadyExtracted, VariantTypeMismatch, VariantsNotExtracted,
};
use cargo_cgp_partial::PartialKind;

use super::support::{Leaf, dependency_tree_leaf};

/// A data-trait leaf `owner` lacks, with the derive a `help` names when one applies.
pub fn unimplemented(owner: &str, trait_name: &str, derive: Option<&str>) -> Leaf {
    Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
        owner: owner.to_owned(),
        trait_name: trait_name.to_owned(),
        derive: derive.map(str::to_owned),
    })
}

/// An extractor of `FooBarBaz` given where the enum itself belongs, with the method a `help` names
/// in place of `downcast`.
pub fn partial_lacks(kind: PartialKind, replacement: Option<&str>) -> Leaf {
    Leaf::PartialLacksDataTrait(PartialLacksDataTrait {
        kind,
        target: "FooBarBaz".to_owned(),
        trait_name: "HasExtractor".to_owned(),
        replacement: replacement.map(|method| SuggestedCall {
            method: method.to_owned(),
            replaces: Some("downcast".to_owned()),
            trait_path: Some("cgp::core::field::impls::CanDowncastFields".to_owned()),
        }),
    })
}

// Property: each extensible-data leaf words the sentence and carries the tree code the error-code
//   catalog's `CGP-E118` to `CGP-E126` and `CGP-E133` give it.
#[test]
fn data_leaves_have_their_sentences_and_codes() {
    let cases = [
        (
            Leaf::FieldAlreadySet(FieldAlreadySet {
                name: "first_name".to_owned(),
                owner: "Person".to_owned(),
                steps: StepsFix::default(),
            }),
            "[CGP-E118] field `first_name` of `Person` is already set",
        ),
        (
            Leaf::FieldsNotSet(FieldsNotSet {
                names: vec!["port".to_owned()],
                owner: "Config".to_owned(),
                steps: StepsFix::default(),
            }),
            "[CGP-E119] field `port` of `Config` is not set",
        ),
        (
            Leaf::FieldsNotSet(FieldsNotSet {
                names: vec!["host".to_owned(), "port".to_owned()],
                owner: "Config".to_owned(),
                steps: StepsFix::default(),
            }),
            "[CGP-E119] fields `host` and `port` of `Config` are not set",
        ),
        (
            Leaf::MissingVariant(MissingVariant {
                name: "Bar".to_owned(),
                owner: "Big".to_owned(),
                similar: None,
            }),
            "[CGP-E120] missing variant `Bar` on `Big`",
        ),
        (
            Leaf::VariantsNotExtracted(VariantsNotExtracted {
                names: vec!["Rectangle".to_owned()],
                owner: "Shape".to_owned(),
            }),
            "[CGP-E121] variant `Rectangle` of `Shape` is not extracted",
        ),
        (
            Leaf::VariantsNotExtracted(VariantsNotExtracted {
                names: vec!["Circle".to_owned(), "Rectangle".to_owned()],
                owner: "Shape".to_owned(),
            }),
            "[CGP-E121] variants `Circle` and `Rectangle` of `Shape` are not extracted",
        ),
        (
            Leaf::VariantTypeMismatch(VariantTypeMismatch {
                name: "Foo".to_owned(),
                owner: "FooBarBaz".to_owned(),
                expected: "u64".to_owned(),
                actual: "u32".to_owned(),
            }),
            "[CGP-E122] variant `Foo` on `FooBarBaz` has type `u32`, but `u64` is required",
        ),
        (
            unimplemented("Shape", "HasFields", Some("HasFields")),
            "[CGP-E123] `Shape` does not implement `HasFields`",
        ),
        (
            Leaf::VariantAlreadyExtracted(VariantAlreadyExtracted {
                name: "Circle".to_owned(),
                owner: "Shape".to_owned(),
            }),
            "[CGP-E124] variant `Circle` of `Shape` is already extracted",
        ),
        (
            Leaf::FieldNotOptional(FieldNotOptional {
                name: "foo".to_owned(),
                owner: "Context".to_owned(),
                convert: None,
            }),
            "[CGP-E125] field `foo` of `Context` is not optional",
        ),
        (
            Leaf::FieldsAreOptional(FieldsAreOptional {
                names: vec!["port".to_owned()],
                owner: "App".to_owned(),
                needed: NeededState::Unset,
            }),
            "[CGP-E133] field `port` of `App` is held as optional, but has to be unset",
        ),
        (
            Leaf::FieldsAreOptional(FieldsAreOptional {
                names: vec!["port".to_owned()],
                owner: "App".to_owned(),
                needed: NeededState::Set,
            }),
            "[CGP-E133] field `port` of `App` is held as optional, but has to be set",
        ),
        (
            Leaf::FieldsAreOptional(FieldsAreOptional {
                names: vec!["port".to_owned(), "name".to_owned()],
                owner: "App".to_owned(),
                needed: NeededState::Set,
            }),
            "[CGP-E133] fields `port` and `name` of `App` are held as optional, but have to be set",
        ),
        (
            partial_lacks(PartialKind::Extractor, None),
            "[CGP-E126] an extractor of `FooBarBaz` does not implement `HasExtractor`",
        ),
        (
            partial_lacks(PartialKind::RefExtractor, None),
            "[CGP-E126] a reference extractor of `FooBarBaz` does not implement `HasExtractor`",
        ),
        (
            partial_lacks(PartialKind::MutExtractor, None),
            "[CGP-E126] a mutable reference extractor of `FooBarBaz` does not implement \
             `HasExtractor`",
        ),
        (
            partial_lacks(PartialKind::Builder, None),
            "[CGP-E126] a builder of `FooBarBaz` does not implement `HasExtractor`",
        ),
    ];
    for (leaf, expected) in cases {
        assert_eq!(dependency_tree_leaf(&leaf), expected);
    }
}
