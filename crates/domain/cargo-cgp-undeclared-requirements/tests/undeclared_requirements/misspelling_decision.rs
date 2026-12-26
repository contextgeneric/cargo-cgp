//! Tests for the decision on a misspelled import, over a program given as lists.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_undeclared_requirements::{
    ClassifyUseTypeMisspelling as _, MeantAssociatedType as _, UseTypeMisspelling, imports_type,
};

use crate::undeclared_requirements::definition_cx::{Kind, ProgramCx, at, declares, shop};

/// The text of the test program up to a name in its method.
const BEFORE: &str = "                                                                                \
                      #[cgp_impl(new GreetHello)]#[use_type(HasErrorType.Eror)] fn greet(&self) -> ";

/// A program whose method names `written` after `BEFORE` and `qualifier`, with the place of the
/// name.
fn writing(qualifier: &str, written: &str) -> (ProgramCx, ByteRange) {
    let mut program = shop();
    let lo = BEFORE.len() + qualifier.len();
    let source = format!("{BEFORE}{qualifier}{written} {{ todo!() }}");
    program.source = Some(source.leak());
    let place = |offset: usize| u32::try_from(offset).expect("a short text");
    let caret = at(place(lo), place(lo + written.len()));
    program.methods[0].0 = at(140, 300);
    (program, caret)
}

// Property: the postcondition of `classify_use_type_misspelling` on what the program writes: a name
//   that it qualified itself is left, and the alias is the misspelled name or one of its own.
#[test]
fn a_bare_name_comes_from_an_import() {
    let classify = |qualifier, written| {
        let (program, caret) = writing(qualifier, written);
        program.classify_use_type_misspelling(caret, "Eror", "HasErrorType", &[])
    };
    let meant = |alias_is_name| UseTypeMisspelling {
        type_name: "Eror".to_owned(),
        trait_name: "HasErrorType".to_owned(),
        similar: "Error".to_owned(),
        alias_is_name,
    };
    assert_eq!(classify("", "Eror"), Some(meant(true)));
    assert_eq!(classify("Option<", "Failure"), Some(meant(false)));
    for qualifier in ["<Self as HasErrorType>::", "<Self as HasErrorType>:: "] {
        assert_eq!(classify(qualifier, "Eror"), None, "after `{qualifier}`");
    }
}

// Property: a name is left outside a definition, where the source is not at hand, and where nothing
//   says which type is meant.
#[test]
fn a_name_without_an_import_to_correct_is_left() {
    let (program, caret) = writing("", "Eror");
    let classify = |program: &ProgramCx, trait_name| {
        program.classify_use_type_misspelling(caret, "Eror", trait_name, &[])
    };
    assert!(classify(&program, "HasErrorType").is_some());
    assert_eq!(
        classify(&program, "HasFailureType"),
        None,
        "an unknown trait"
    );
    let mut outside = program.clone();
    outside.methods.clear();
    assert_eq!(classify(&outside, "HasErrorType"), None, "no definition");
    let mut unread = program.clone();
    unread.source = None;
    assert_eq!(classify(&unread, "HasErrorType"), None, "no source");
    // The path is then the program's own, as one that its macro writes around the name.
    let mut without = program;
    let source = without.source.expect("the source is at hand");
    without.source = Some(source.replace("Eror)]", "Text)]").leak());
    assert_eq!(classify(&without, "HasErrorType"), None, "no import of it");
}

// Property: a text imports a type when the arguments of a `#[use_type]` in it hold the type's name
//   as a whole word, whatever other arguments stand there.
#[test]
fn an_import_names_the_type_among_its_arguments() {
    for (text, expected) in [
        ("#[use_type(HasErrorType.Eror)]", true),
        ("#[use_type(HasErrorType.Eror)] fn", true),
        (
            "#[use_type(HasNameType.Name, HasErrorType.{Eror as E})]",
            true,
        ),
        ("#[use_type(\n    HasErrorType.{open Eror},\n)]", true),
        (
            "#[use_type(HasNameType.Name)] #[use_type(HasErrorType.Eror)]",
            true,
        ),
        ("", false),
        ("Eror", false),
        ("#[uses(Eror)]", false),
        ("#[use_type(HasErrorType.Erors)]", false),
        ("#[use_type(HasErrorType.My_Eror)]", false),
        ("#[use_type(HasErrorType.Error)] fn eror() -> Eror", false),
    ] {
        assert_eq!(imports_type(text, "Eror"), expected, "`{text}`");
    }
}

/// The type that an import of `type_name` from `trait_name` means in `program`.
fn meant(
    program: &ProgramCx,
    type_name: &str,
    trait_name: &str,
    notes: &[ByteRange],
) -> Option<String> {
    program.meant_associated_type(type_name, trait_name, notes)
}

// Property: the only type of a trait is meant whatever the import says, and among several or none
//   the one that the import misspells is. A function of the trait is no type.
#[test]
fn the_type_meant_is_the_only_one_or_the_near_miss() {
    let mut program = shop();
    let two = declares("shop::HasShape", Kind::Plain, 60, &["Scalar", "Unit"]);
    program
        .traits
        .extend([two, declares("shop::HasNothing", Kind::Plain, 80, &[])]);
    let only = program.trait_at("cgp::HasErrorType");
    only.items.push(("Eror", at(45, 48), false));
    assert_eq!(
        meant(&program, "Weight", "HasErrorType", &[]).as_deref(),
        Some("Error")
    );
    assert_eq!(
        meant(&program, "Scalr", "HasShape", &[]).as_deref(),
        Some("Scalar")
    );
    assert_eq!(
        meant(&program, "Unti", "shop::HasShape", &[]).as_deref(),
        Some("Unit")
    );
    assert_eq!(meant(&program, "Weight", "HasShape", &[]), None);
    assert_eq!(meant(&program, "Scalr", "HasNothing", &[]), None);
}

// Property: of several traits of the name, the one with an item that a note is on is meant, and
//   none is without such a note or with one on two of them. One trait alone needs no note.
#[test]
fn a_note_tells_two_traits_of_a_name_apart() {
    let mut program = shop();
    let noted = [at(62, 64)];
    assert_eq!(
        meant(&program, "Eror", "HasErrorType", &noted).as_deref(),
        Some("Error")
    );
    let mut other = declares("other::HasErrorType", Kind::Plain, 60, &["Failure"]);
    other.items.push(("fail", at(70, 80), false));
    program.traits.push(other);
    let name = "HasErrorType";
    for note in [at(62, 64), at(75, 76)] {
        assert_eq!(
            meant(&program, "Eror", name, &[note]).as_deref(),
            Some("Failure")
        );
    }
    assert_eq!(
        meant(&program, "Eror", name, &[at(0, 5), at(41, 44)]).as_deref(),
        Some("Error")
    );
    assert_eq!(meant(&program, "Eror", name, &[]), None);
    assert_eq!(meant(&program, "Eror", name, &[at(90, 95)]), None);
    assert_eq!(
        meant(&program, "Eror", name, &[at(41, 44), at(62, 64)]),
        None
    );
}
