//! Tests for the unimported abstract-type wording (`[CGP-E035]`).
//!
//! `PlanUnimportedAbstractType` and `HelpUnimportedAbstractType` word the
//! rustc-free [`UnimportedAbstractType`] model, here over hand-built values. The decision
//! fills the model in when a CGP definition names an abstract type it never imports.

use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};
use cargo_cgp_undeclared_requirements::{
    HelpUnimportedAbstractType, PlanUnimportedAbstractType, UnimportedAbstractType,
};

fn unimported() -> UnimportedAbstractType {
    UnimportedAbstractType {
        type_name: "Error".to_owned(),
        trait_name: "HasErrorType".to_owned(),
    }
}

#[test]
fn the_header_names_the_abstract_type() {
    assert_eq!(
        PlanUnimportedAbstractType::plan_class(&(), &unimported()).header,
        "[CGP-E035] the abstract type `Error` is used but not imported",
    );
}

#[test]
fn the_help_names_the_import_to_write() {
    assert_eq!(
        HelpUnimportedAbstractType::class_helps(&(), &unimported()),
        ["import it with `#[use_type(HasErrorType.Error)]`"],
    );
}
