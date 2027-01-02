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
    program.around[0].0 = at(140, 300);
    program.paths = vec![(caret, "cgp::HasErrorType")];
    (program, caret)
}

// Property: the postcondition of `classify_use_type_misspelling` on what the program writes: a name
//   that it qualified itself is left, and the alias is the misspelled name or one of its own. The
//   trait has the name that the program knows it by.
#[test]
fn a_bare_name_comes_from_an_import() {
    let classify = |qualifier, written| {
        let (program, caret) = writing(qualifier, written);
        program.classify_use_type_misspelling(caret, "Eror", "FailsWith")
    };
    let meant = |alias_is_name| UseTypeMisspelling {
        type_name: "Eror".to_owned(),
        trait_name: "FailsWith".to_owned(),
        similar: "Error".to_owned(),
        alias_is_name,
    };
    assert_eq!(classify("", "Eror"), Some(meant(true)));
    assert_eq!(classify("Option<", "Failure"), Some(meant(false)));
    for qualifier in ["<Self as HasErrorType>::", "<Self as HasErrorType>:: "] {
        assert_eq!(classify(qualifier, "Eror"), None, "after `{qualifier}`");
    }
}

// Property: a name is left outside a definition, where the source is not at hand, where its path
//   goes through no trait, and where nothing says which type is meant.
#[test]
fn a_name_without_an_import_to_correct_is_left() {
    let (program, caret) = writing("", "Eror");
    let classify =
        |program: &ProgramCx| program.classify_use_type_misspelling(caret, "Eror", "HasErrorType");
    assert!(classify(&program).is_some());
    let mut unresolved = program.clone();
    unresolved.paths.clear();
    assert_eq!(classify(&unresolved), None, "no trait behind the path");
    let mut outside = program.clone();
    outside.around.clear();
    assert_eq!(classify(&outside), None, "no definition");
    let mut unread = program.clone();
    unread.source = None;
    assert_eq!(classify(&unread), None, "no source");
    // The path is then the program's own, as one that its macro writes around the name.
    let mut without = program;
    let source = without.source.expect("the source is at hand");
    without.source = Some(source.replace("Eror)]", "Text)]").leak());
    assert_eq!(classify(&without), None, "no import of it");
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

// Property: the only type of a trait is meant whatever the import says, and among several or none
//   the one that the import misspells is.
#[test]
fn the_type_meant_is_the_only_one_or_the_near_miss() {
    let mut program = shop();
    program.traits.extend([
        declares("shop::HasShape", Kind::Plain, &["Scalar", "Unit"]),
        declares("shop::HasNothing", Kind::Plain, &[]),
    ]);
    for (trait_did, type_name, expected) in [
        ("cgp::HasErrorType", "Weight", Some("Error")),
        ("shop::HasShape", "Scalr", Some("Scalar")),
        ("shop::HasShape", "Unti", Some("Unit")),
        ("shop::HasShape", "Weight", None),
        ("shop::HasNothing", "Scalr", None),
    ] {
        let meant = program.meant_associated_type(type_name, trait_did);
        assert_eq!(meant.as_deref(), expected, "`{type_name}` of `{trait_did}`");
    }
}
