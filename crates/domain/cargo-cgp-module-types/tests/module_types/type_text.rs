//! Tests for the reading of a printed type.

use cargo_cgp_module_types::{Mention, read_type};

use crate::module_types::program_cx::shapes_and_tags;

/// The associated type on `context`, with the arguments of the trait and its own.
fn projection<'a>(context: &'a str, trait_args: &'a str, args: &'a str) -> Mention<'a> {
    Mention::Projection {
        context,
        trait_args,
        args,
    }
}

/// Check the places that `text` has for the types of the program, by their position in the list,
/// and the texts between them.
fn check(text: &str, mentions: &[(usize, Mention<'_>)], between: &[&str]) {
    let types = shapes_and_tags();
    let read = read_type(text, &types);
    assert_eq!(read.mentions, mentions, "{text}");
    assert_eq!(read.between, between, "{text}");
}

// Property: each associated type of a module's trait and each inner item is taken out with its
//   arguments, and the rest of the text stays, in turn.
#[test]
fn the_places_of_module_types_are_taken_out() {
    check(
        "<C as shapes::HasShapeTypes>::Label",
        &[(0, projection("C", "", ""))],
        &["", ""],
    );
    check(
        "&(shapes::shapes_types::Label<<C as HasName>::Name>, _, <C as shapes::HasShapeTypes>::Color)",
        &[
            (
                0,
                Mention::Inner {
                    args: "<<C as HasName>::Name>",
                },
            ),
            (1, projection("C", "", "")),
        ],
        &["&(", ", _, ", ")"],
    );
    check(
        "Option<<C as tags::Tags<u8, 3>>::Tagged<Vec<u32>>>",
        &[(2, projection("C", "<u8, 3>", "<Vec<u32>>"))],
        &["Option<", ">"],
    );
    check("Vec<u8>", &[], &["Vec<u8>"]);
}

// Concern: the context can be a type with brackets, an arrow, or an ` as ` of its own.
// Handled: the ` as ` that stands in no brackets ends it.
#[test]
fn a_context_with_brackets_is_read_whole() {
    for context in [
        "App<<B as T>::X>",
        "fn(A) -> B",
        "(A, [B; 3])",
        "&'a dyn Fn(A) -> B",
    ] {
        check(
            &format!("<{context} as shapes::HasShapeTypes>::Label"),
            &[(0, projection(context, "", ""))],
            &["", ""],
        );
    }
}

// Concern: another name can begin or end with that of a type, a trait, or an inner item.
// Handled: only the whole name counts.
#[test]
fn a_name_that_only_holds_a_types_name_is_left() {
    for text in [
        "<C as shapes::HasShapeTypes>::LabelText",
        "<C as shapes::HasShapeTypesAndMore>::Label",
        "<C as other::shapes::HasShapeTypes>::Label",
        "shapes::shapes_types::LabelText<u8>",
        "my_shapes::shapes_types::Label<u8>",
        "shapes::shapes_types::Label::Inner",
        "<C as shapes::HasShapeTypes>",
        "<C>::Label",
        "<C as shapes::HasShapeTypes",
    ] {
        check(text, &[], &[text]);
    }
}
