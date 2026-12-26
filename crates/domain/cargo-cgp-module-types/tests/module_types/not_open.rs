//! Tests for the wording of a module type that is not open.

use cargo_cgp_module_types::{
    ModuleTypeNotOpen, UnopenedType, module_type_not_open_help, plan_module_type_not_open,
};

/// The types to open, each by its name and its trait.
fn not_open(types: &[(&str, &str)]) -> ModuleTypeNotOpen {
    let types = types.iter().map(|(name, trait_name)| UnopenedType {
        name: (*name).to_owned(),
        trait_name: (*trait_name).to_owned(),
    });
    ModuleTypeNotOpen {
        types: types.collect(),
    }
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
            "[CGP-E073] the module types `Label`, `Tagged<u32>`, and `Color` of `HasShapeTypes` and \
             `Tags<u8>` are not open here",
            "open them in the definition's `#[use_type]`, as `#[use_type(HasShapeTypes.{open Label, \
             open Color}, Tags<u8>.{open Tagged<u32>})]`",
        ),
    ] {
        assert_eq!(plan_module_type_not_open(&mistake), header);
        assert_eq!(module_type_not_open_help(&mistake), help);
    }
}
