//! Tests for the wording of an impl that overlaps a `#[cgp_auto_dispatch]` trait's blanket impl
//! (`[CGP-E023]`).
//!
//! The header, the note, and the help are pure functions over the rustc-free
//! [`AutoDispatchOverlap`] model, driven here over hand-built values. The decision fills the model
//! in from the two impls that the compiler reports.

use cargo_cgp_dispatch_overlaps::{
    AutoDispatchOverlap, HelpAutoDispatchOverlap, OverlapTarget, PlanAutoDispatchOverlap,
};
use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};

/// An impl of `HasArea` for `self_ty`, which is `target`.
fn overlap(self_ty: &str, target: OverlapTarget) -> AutoDispatchOverlap {
    AutoDispatchOverlap {
        trait_name: "HasArea".to_owned(),
        self_ty: self_ty.to_owned(),
        target,
    }
}

// Property: for all targets, the header names the trait and the impl's type in one form (the
//   error-code catalog's `CGP-E023`).
#[test]
fn the_header_names_the_trait_and_the_type() {
    for (self_ty, target) in [
        ("Nil", OverlapTarget::Nil),
        ("String", OverlapTarget::Foreign),
        ("f64", OverlapTarget::BuiltIn),
        ("Shape", OverlapTarget::Extensible),
    ] {
        assert_eq!(
            PlanAutoDispatchOverlap::plan_class(&(), &overlap(self_ty, target)).header,
            format!(
                "[CGP-E023] `#[cgp_auto_dispatch]` implements `HasArea` for every extensible type, \
                 so the impl for `{self_ty}` overlaps it"
            ),
        );
    }
}

// Property: a type of another crate overlaps because its crate may make it extensible, and the
//   help moves the impl to a local payload struct, one for each fieldless variant when the type is
//   `Nil` (the catalog's note and fix for `CGP-E023`).
#[test]
fn a_type_of_another_crate_moves_into_a_local_payload() {
    let nil = overlap("Nil", OverlapTarget::Nil);
    assert_eq!(
        PlanAutoDispatchOverlap::plan_class(&(), &nil).notes,
        ["`Nil` belongs to another crate, which may make it an extensible type in a later version"],
    );
    assert_eq!(
        HelpAutoDispatchOverlap::class_helps(&(), &nil),
        [
            "give each fieldless variant a local payload struct, and implement `HasArea` for that \
             struct, or dispatch the enum with `#[derive_dispatch]`"
        ],
    );
    let foreign = overlap("String", OverlapTarget::Foreign);
    assert_eq!(
        PlanAutoDispatchOverlap::plan_class(&(), &foreign).notes,
        [
            "`String` belongs to another crate, which may make it an extensible type in a later version"
        ],
    );
    assert_eq!(
        HelpAutoDispatchOverlap::class_helps(&(), &foreign),
        [
            "hold `String` in a local payload struct, and implement `HasArea` for that struct, or \
             dispatch the enum with `#[derive_dispatch]`"
        ],
    );
}

// Property: a built-in type overlaps because another crate may make it extensible, and the help is
//   that for a type of another crate.
#[test]
fn a_built_in_type_moves_into_a_local_payload() {
    let built_in = overlap("(f64, f64)", OverlapTarget::BuiltIn);
    assert_eq!(
        PlanAutoDispatchOverlap::plan_class(&(), &built_in).notes,
        ["`(f64, f64)` is a built-in type, which another crate may make an extensible type"],
    );
    let foreign = overlap("(f64, f64)", OverlapTarget::Foreign);
    assert_eq!(
        HelpAutoDispatchOverlap::class_helps(&(), &built_in),
        HelpAutoDispatchOverlap::class_helps(&(), &foreign),
    );
}

// Property: a type behind an associated type overlaps because another crate may make it extensible,
//   and nothing says who defines it. The help is that for a type of another crate.
#[test]
fn an_associated_type_moves_into_a_local_payload() {
    let associated = overlap("String", OverlapTarget::Associated);
    assert_eq!(
        PlanAutoDispatchOverlap::plan_class(&(), &associated).notes,
        ["another crate may make `String` an extensible type"],
    );
    let foreign = overlap("String", OverlapTarget::Foreign);
    assert_eq!(
        HelpAutoDispatchOverlap::class_helps(&(), &associated),
        HelpAutoDispatchOverlap::class_helps(&(), &foreign),
    );
}

// Property: an extensible type overlaps because the macro already covers it, and the help removes
//   the impl (the catalog's note and fix for `CGP-E023`).
#[test]
fn an_extensible_type_needs_no_impl() {
    let extensible = overlap("Shape", OverlapTarget::Extensible);
    assert_eq!(
        PlanAutoDispatchOverlap::plan_class(&(), &extensible).notes,
        [
            "`Shape` is an extensible type, so the macro already implements `HasArea` for it by \
             calling each variant's payload"
        ],
    );
    assert_eq!(
        HelpAutoDispatchOverlap::class_helps(&(), &extensible),
        [
            "remove the impl for `Shape`, or use `#[derive_dispatch]` on a component for an enum \
             whose behavior differs from its payloads'"
        ],
    );
}
