//! Tests for the fixes of a wiring name.

use cargo_cgp_wiring_names::{ComponentNotImported, ImportFix as _, NameFix as _, UsePlace};

use crate::wiring_names::names_cx::{At, GREETER, NamesCx, program};

/// Where the name of each test is.
const NAME: At = At(40, "GreeterComponent");

// Property: the postcondition of `name_fix`, with the name unchanged as a part of its own.
#[test]
fn the_parts_of_a_fix_follow_the_source() {
    let (early, late) = (At(3, ""), At(70, ""));
    let edits = vec![(late, "late".to_owned()), (early, "early".to_owned())];
    let fix = program(&[]).name_fix("repair it", edits, NAME, true);
    let fix = fix.expect("each place can be edited");
    let parts = [
        (early, "early".to_owned()),
        (NAME, "GreeterComponent".to_owned()),
        (late, "late".to_owned()),
    ];
    assert_eq!(fix.parts, parts);
    assert_eq!(fix.message, "repair it");
    assert!(fix.machine_applicable);
}

// Property: a fix needs a name and edits that the program can edit.
#[test]
fn a_place_that_a_macro_wrote_has_no_fix() {
    let place = At(3, "");
    for by_macro in [NAME, place] {
        let cx = NamesCx {
            by_macro: vec![by_macro],
            ..program(&[])
        };
        let edits = vec![(place, "text".to_owned())];
        assert_eq!(cx.name_fix("repair it", edits, NAME, true), None);
    }
}

// Property: the import goes to the place of a `use` line, with its indentation, and is
//   machine-applicable exactly when one path imports the component.
#[test]
fn an_import_is_a_line_at_the_place_of_a_use() {
    let name = ComponentNotImported {
        component: "GreeterComponent".to_owned(),
        path: "crate::shop::GreeterComponent".to_owned(),
    };
    for (before_use, several_paths, line) in [
        (true, vec![], "    use crate::shop::GreeterComponent;\n"),
        (
            false,
            vec![GREETER.marker],
            "    use crate::shop::GreeterComponent;\n\n",
        ),
    ] {
        let one_path = several_paths.is_empty();
        let cx = NamesCx {
            use_place: Some(UsePlace::<NamesCx> {
                span: At(0, ""),
                indent: "    ".to_owned(),
                before_use,
            }),
            several_paths,
            ..program(&[GREETER])
        };
        let fix = cx.import_fix("Person", GREETER.marker, &name, NAME);
        let fix = fix.expect("the module has a place");
        assert_eq!(fix.parts[0], (At(0, ""), line.to_owned()));
        assert_eq!(fix.machine_applicable, one_path);
    }
    let without_place = NamesCx {
        use_place: None,
        ..program(&[GREETER])
    };
    let fix = without_place.import_fix("Person", GREETER.marker, &name, NAME);
    assert_eq!(fix, None, "no place for the line");
}
