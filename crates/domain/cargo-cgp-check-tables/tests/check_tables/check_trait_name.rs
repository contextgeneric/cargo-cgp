//! Tests for where the name of two check traits comes from.

use cargo_cgp_check_tables::CheckForm::{CheckComponents, DelegateAndCheckComponents};
use cargo_cgp_check_tables::{CheckForm, CheckTraitName, check_trait_name};

/// Check that `name`, of the traits of two tables that `first` and `second` wrote, is derived from
/// `context`, or that the program gave it where there is none.
fn check_name(name: &str, first: &CheckForm, second: &CheckForm, context: Option<&str>) {
    let expected = match context {
        Some(context) => CheckTraitName::Derived {
            context: context.to_owned(),
        },
        None => CheckTraitName::Given {
            check_trait: name.to_owned(),
        },
    };
    assert_eq!(
        check_trait_name(name, first, second),
        expected,
        "`{name}` from {first:?} and {second:?}"
    );
}

// Property: the postcondition of `check_trait_name`, over each pair of macros, with a name of each
//   macro's form, each prefix alone, and a name of neither form.
#[test]
fn a_name_is_derived_when_one_macro_would_give_it_to_both() {
    for (first, second, derived) in [
        (&CheckComponents, &CheckComponents, "__CheckApp"),
        (
            &DelegateAndCheckComponents,
            &DelegateAndCheckComponents,
            "__CanUseApp",
        ),
        (&CheckComponents, &DelegateAndCheckComponents, "none"),
        (&DelegateAndCheckComponents, &CheckComponents, "none"),
    ] {
        for name in [
            "__CheckApp",
            "__CanUseApp",
            "__Check",
            "__CanUse",
            "CheckApp",
        ] {
            check_name(name, first, second, (name == derived).then_some("App"));
        }
    }
}
