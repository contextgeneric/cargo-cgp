//! Tests for the undeclared-trait wording (`[CGP-E030]`).
//!
//! `PlanUndeclaredTrait` and `HelpUndeclaredTrait` word the rustc-free [`UndeclaredTrait`] model,
//! here over hand-built values. The decision fills the model in when a `#[cgp_fn]` or `#[cgp_impl]`
//! body calls a trait its `#[uses(…)]` list omits.

use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};
use cargo_cgp_undeclared_traits::{HelpUndeclaredTrait, PlanUndeclaredTrait, UndeclaredTrait};

fn undeclared(trait_name: &str, bound: Option<&str>, unresolved: &[&str]) -> UndeclaredTrait {
    UndeclaredTrait {
        trait_name: trait_name.to_owned(),
        bound: bound.map(str::to_owned),
        unresolved: unresolved.iter().map(|name| (*name).to_owned()).collect(),
        is_advisable: true,
    }
}

// Property: the postcondition of `PlanUndeclaredTrait`. Two known bounds of one trait have two
//   headers.
#[test]
fn the_header_names_the_bound_that_the_call_fixes() {
    for (bound, unresolved, named) in [
        (Some("CanPair"), &[][..], "CanPair"),
        (Some("CanPair<u8>"), &[], "CanPair<u8>"),
        (Some("CanPair<bool>"), &[], "CanPair<bool>"),
        // One argument that the call leaves open is enough for the trait's name alone.
        (Some("CanPair<u8, B>"), &["B"], "CanPair"),
        (Some("CanPair<A, B>"), &["A", "B"], "CanPair"),
        (None, &[], "CanPair"),
    ] {
        assert_eq!(
            PlanUndeclaredTrait::plan_class(&(), &undeclared("CanPair", bound, unresolved)).header,
            format!("[CGP-E030] the trait `{named}` is used but not declared as a dependency"),
            "bound {bound:?}, unresolved {unresolved:?}",
        );
    }
}

// Property: the help is there exactly when the bound can be written and declaring it would mend the
//   call, and the header does not depend on the second.
#[test]
fn a_bound_that_would_not_mend_the_call_has_no_help() {
    for (bound, unresolved) in [
        (Some("CanPair<u8>"), &[][..]),
        (Some("CanPair<A>"), &["A"]),
        (None, &[]),
    ] {
        let advised = undeclared("CanPair", bound, unresolved);
        let not_advised = UndeclaredTrait {
            is_advisable: false,
            ..advised.clone()
        };
        assert_eq!(
            HelpUndeclaredTrait::class_helps(&(), &advised).len(),
            usize::from(bound.is_some())
        );
        let helps = HelpUndeclaredTrait::class_helps(&(), &not_advised);
        assert!(helps.is_empty(), "{bound:?}");
        assert_eq!(
            PlanUndeclaredTrait::plan_class(&(), &not_advised).header,
            PlanUndeclaredTrait::plan_class(&(), &advised).header
        );
    }
}

#[test]
fn the_help_names_the_uses_attribute_to_write() {
    assert_eq!(
        HelpUndeclaredTrait::class_helps(&(), &undeclared("GetCount", Some("GetCount"), &[])),
        ["declare it as a dependency with `#[uses(GetCount)]`"],
    );
}

#[test]
fn a_generic_trait_is_declared_with_the_arguments_the_call_fixes() {
    let model = undeclared("CanFormatPair", Some("CanFormatPair<(u32, u64)>"), &[]);
    // The help writes the arguments too, since `#[uses(CanFormatPair)]` would not compile.
    assert_eq!(
        HelpUndeclaredTrait::class_helps(&(), &model),
        ["declare it as a dependency with `#[uses(CanFormatPair<(u32, u64)>)]`"],
    );
}

#[test]
fn a_parameter_the_call_does_not_give_away_is_left_for_the_reader() {
    let one = undeclared(
        "CanRaiseError",
        Some("CanRaiseError<SourceError>"),
        &["SourceError"],
    );
    assert_eq!(
        HelpUndeclaredTrait::class_helps(&(), &one),
        [
            "declare it as a dependency with `#[uses(CanRaiseError<SourceError>)]`, with the type \
             the call uses in place of `SourceError`"
        ],
    );
    let two = undeclared("CanPair", Some("CanPair<A, B>"), &["A", "B"]);
    assert_eq!(
        HelpUndeclaredTrait::class_helps(&(), &two),
        [
            "declare it as a dependency with `#[uses(CanPair<A, B>)]`, with the types the call \
             uses in place of `A` and `B`"
        ],
    );
}

#[test]
fn no_help_is_given_when_the_bound_cannot_be_written() {
    assert!(
        HelpUndeclaredTrait::class_helps(&(), &undeclared("HasReference", None, &[])).is_empty()
    );
}
