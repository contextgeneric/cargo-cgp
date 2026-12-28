//! Tests for the decision on the types of a module that a definition does not open.

use cargo_cgp_module_types::{ClassifyModuleTypeNotOpen as _, DefinitionContexts, UnopenedType};

use crate::module_types::program_cx::{contexts, module_type, shapes_and_tags, with_types};

/// A place in the body of the definition.
const CARET: &str = "the body";
/// The associated type `Label` on the context of a definition.
const LABEL: &str = "<__Context__ as shapes::HasShapeTypes>::Label";
/// The associated type `Color`.
const COLOR: &str = "<__Context__ as shapes::HasShapeTypes>::Color";
/// The inner item behind [`LABEL`].
const INNER_LABEL: &str = "shapes::shapes_types::Label<<__Context__ as HasName>::Name>";
/// The inner item behind [`COLOR`].
const INNER_COLOR: &str = "shapes::shapes_types::Color<<__Context__ as HasName>::Name>";

/// Check which types, each with its trait, have to be opened for `expected` and `found` to be one,
/// in either order of the two.
fn check(expected: &str, found: &str, unopened: &[(&str, &str)]) {
    let program = with_types(shapes_and_tags());
    for (one, other) in [(expected, found), (found, expected)] {
        let types = program
            .classify_module_type_not_open(CARET, one, other)
            .map_or_else(Vec::new, |mistake| mistake.types);
        assert_eq!(types, unopened_types(unopened), "{one} and {other}");
    }
}

/// The types, each by its name and its trait.
fn unopened_types(types: &[(&str, &str)]) -> Vec<UnopenedType> {
    let types = types.iter().map(|(name, trait_name)| UnopenedType {
        name: (*name).to_owned(),
        trait_name: (*trait_name).to_owned(),
        in_context: None,
    });
    types.collect()
}

// Property: an associated type of a module's trait set against its inner item is a type to open,
//   at the top or inside another type, on either side. Several are listed once each.
#[test]
fn a_type_set_against_its_inner_item_is_to_open() {
    check(LABEL, INNER_LABEL, &[("Label", "HasShapeTypes")]);
    check(
        &format!("Option<&{LABEL}>"),
        &format!("Option<&{INNER_LABEL}>"),
        &[("Label", "HasShapeTypes")],
    );
    check(
        &format!("({LABEL}, _, {INNER_COLOR}, {LABEL})"),
        &format!("({INNER_LABEL}, _, {COLOR}, {INNER_LABEL})"),
        &[("Label", "HasShapeTypes"), ("Color", "HasShapeTypes")],
    );
}

// Property: a mismatch that opening does not end is left.
// Concern: a second mistake in the same type would be hidden behind the first.
// Handled: the two have to be equal apart from the types to open.
#[test]
fn a_mismatch_with_another_part_is_left() {
    check(&format!("Option<{LABEL}>"), INNER_LABEL, &[]);
    check(
        &format!("({LABEL}, u8)"),
        &format!("({INNER_LABEL}, u16)"),
        &[],
    );
    check(LABEL, INNER_COLOR, &[]);
    check(INNER_LABEL, INNER_COLOR, &[]);
    check(LABEL, COLOR, &[]);
    check(INNER_LABEL, "shapes::shapes_types::Label<u8>", &[]);
    check("u8", "u16", &[]);
    check(LABEL, LABEL, &[]);
}

// Property: both have to be of one context of a CGP definition.
// Concern: an inner item of another context reads almost the same, and one over concrete types
//   names no context at all.
// Handled: the arguments have to name the context, and may ask no other type for one of its own.
#[test]
fn a_type_of_another_context_is_left() {
    check(
        LABEL,
        "shapes::shapes_types::Label<<Shop as HasName>::Name>",
        &[],
    );
    check(
        LABEL,
        "shapes::shapes_types::Label<<__Context__ as HasName>::Name, <Shop as HasName>::Name>",
        &[],
    );
    check(LABEL, "shapes::shapes_types::Label<String>", &[]);
    check(LABEL, "shapes::shapes_types::Label", &[]);
    check(
        "<Mall as shapes::HasShapeTypes>::Label",
        "shapes::shapes_types::Label<<Mall as HasName>::Name>",
        &[],
    );
    // A type that holds the context itself is of the context.
    check(
        LABEL,
        "shapes::shapes_types::Label<__Context__>",
        &[("Label", "HasShapeTypes")],
    );
}

// Property: the type and its trait keep the arguments that the program can write. Arguments with a
//   lifetime, a part that rustc left out, or a name of a macro read as `…`.
#[test]
fn the_arguments_of_a_generic_module_are_kept() {
    let inner = "tags::tags_types::Tagged<<__Context__ as HasUnit>::Unit, _>";
    for (trait_args, args, trait_name, name) in [
        ("<u8, 3>", "<Vec<u32>>", "Tags<u8, 3>", "Tagged<Vec<u32>>"),
        ("<'_, u8>", "<_>", "Tags<…>", "Tagged<…>"),
        ("<<__Context__ as HasUnit>::Unit>", "", "Tags<…>", "Tagged"),
    ] {
        check(
            &format!("<__Context__ as tags::Tags{trait_args}>::Tagged{args}"),
            inner,
            &[(name, trait_name)],
        );
    }
}

// Concern: two modules can have a trait of one name, so the name alone would not tell which type to
//   open.
// Handled: each trait then has its path, without the private module that holds it.
#[test]
fn traits_that_share_a_name_have_their_paths() {
    let program = with_types(vec![
        module_type("Slot", "shop::slot_types", "HasSlotTypes"),
        module_type("Slot", "mall::slot_types", "HasSlotTypes"),
    ]);
    let mistake = |of: &str, behind: &str| {
        program.classify_module_type_not_open(
            CARET,
            &format!("<__Context__ as {of}::slot_types::HasSlotTypes>::Slot"),
            &format!(
                "{behind}::slot_types::slot_types_types::Slot<<__Context__ as HasUnit>::Unit>"
            ),
        )
    };
    for outer in ["shop", "mall"] {
        let types = mistake(outer, outer).expect("a type to open").types;
        let trait_name = format!("{outer}::HasSlotTypes");
        assert_eq!(types, unopened_types(&[("Slot", &trait_name)]));
    }
    assert_eq!(mistake("shop", "mall"), None);
}

// Property: the context is the one of the definition around the place, whatever its name, or
//   another type parameter of it, which the type to open then names. Outside a definition nothing
//   is to open.
#[test]
fn the_context_is_a_parameter_of_the_definition() {
    let decide = |contexts: Option<DefinitionContexts>| {
        let mut program = with_types(shapes_and_tags());
        program.definition_contexts = contexts;
        let mistake = program.classify_module_type_not_open(
            CARET,
            "<Shop as shapes::HasShapeTypes>::Label",
            "shapes::shapes_types::Label<<Shop as HasName>::Name>",
        );
        mistake.map(|mistake| mistake.types)
    };
    let label = unopened_types(&[("Label", "HasShapeTypes")]);
    let mut label_of_shop = label.clone();
    label_of_shop[0].in_context = Some("Shop".to_owned());
    assert_eq!(decide(contexts(Some("Shop"), &["Mall"])), Some(label));
    assert_eq!(
        decide(contexts(Some("__Context__"), &["Mall", "Shop"])),
        Some(label_of_shop.clone())
    );
    assert_eq!(decide(contexts(None, &["Shop"])), Some(label_of_shop));
    assert_eq!(decide(contexts(Some("__Context__"), &["Mall"])), None);
    assert_eq!(decide(None), None);
}
