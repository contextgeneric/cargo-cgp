//! Tests for the wording of a module type that is not open.

use cargo_cgp_module_types::{
    HelpModuleTypeNotOpen, ModuleTypeNotOpen, PlanModuleTypeNotOpen, UnopenedType,
};
use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};

/// The types to open, each by its name and its trait.
fn not_open(types: &[(&str, &str)]) -> ModuleTypeNotOpen {
    let types = types.iter().map(|(name, trait_name)| UnopenedType {
        name: (*name).to_owned(),
        trait_name: (*trait_name).to_owned(),
        in_context: None,
    });
    ModuleTypeNotOpen {
        types: types.collect(),
    }
}

// Concern: `#[use_type]` refuses two imports under one name, as those of `Tagged<u8>` and
//   `Tagged<u32>`, or of the `Slot` of two modules.
// Handled: each but the first is renamed.
#[test]
fn types_that_share_a_name_are_opened_under_different_names() {
    let mistake = not_open(&[
        ("Tagged<u8>", "Tags"),
        ("Tagged<u32>", "Tags"),
        ("Tag", "Tags"),
        ("Tagged", "Badges"),
    ]);
    assert_eq!(
        HelpModuleTypeNotOpen::class_helps(&(), &mistake),
        [
            "open them in the definition's `#[use_type]`, as `#[use_type(Tags.{open Tagged<u8>, \
             open Tagged<u32> as Tagged2, open Tag}, Badges.{open Tagged as Tagged3})]`"
        ]
    );
}

// Property: a type of another parameter of the definition is opened with an `in`, in an import
//   apart from that of the definition's own context.
#[test]
fn a_type_of_another_parameter_is_opened_in_it() {
    let mut mistake = not_open(&[("Label", "HasShapeTypes"), ("Color", "HasShapeTypes")]);
    mistake.types[1].in_context = Some("Item".to_owned());
    assert_eq!(
        HelpModuleTypeNotOpen::class_helps(&(), &mistake),
        [
            "open them in the definition's `#[use_type]`, as `#[use_type(HasShapeTypes.{open \
             Label}, HasShapeTypes.{open Color} in Item)]`"
        ]
    );
}

// Property: the header names each type and each trait once, and the help opens every type, with one
//   import for each trait.
#[test]
fn the_types_to_open_are_named_with_their_imports() {
    for (mistake, header, help) in [
        (
            not_open(&[("Label", "HasShapeTypes")]),
            "[CGP-E073] the module type `Label` of `HasShapeTypes` is not open here",
            "open it in the definition's `#[use_type]`, as `#[use_type(HasShapeTypes.{open Label})]`",
        ),
        (
            not_open(&[
                ("Label", "HasShapeTypes"),
                ("Tagged<u32>", "Tags<u8>"),
                ("Color", "HasShapeTypes"),
            ]),
            "[CGP-E073] the module types `Label`, `Tagged<u32>`, and `Color` of `HasShapeTypes` \
             and `Tags<u8>` are not open here",
            "open them in the definition's `#[use_type]`, as `#[use_type(HasShapeTypes.{open \
             Label, open Color}, Tags<u8>.{open Tagged<u32>})]`",
        ),
    ] {
        assert_eq!(
            PlanModuleTypeNotOpen::plan_class(&(), &mistake).header,
            header
        );
        assert_eq!(HelpModuleTypeNotOpen::class_helps(&(), &mistake), [help]);
    }
}
