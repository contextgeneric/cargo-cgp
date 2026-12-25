//! `CanResolveProjection` on the compiler's context, over types that the compiler built.

use cargo_cgp_facts::CanResolveProjection as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_solver::support::with_subject;

/// An abstract type that `App` chooses by its wiring and `Bare` by an impl.
const SHOP: &str = "#[cgp_type]\n\
                    pub trait HasUnitType { type Unit; }\n\
                    pub struct App;\n\
                    delegate_components! { App { UnitTypeProviderComponent: UseType<u64> } }\n\
                    pub struct Bare;\n\
                    impl HasUnitType for Bare { type Unit = Vec<<App as HasUnitType>::Unit>; }";

/// Check what the compiler's context resolves the type of `alias` to.
fn check_resolved(alias: &str, expected: Option<&str>) {
    with_subject(SHOP, alias, |cx, ty, _| {
        let resolved = cx.resolve_projection(ty);
        let shown = resolved.map(|ty| with_forced_trimmed_paths!(ty.to_string()));
        assert_eq!(shown.as_deref(), expected, "resolving `{alias}`");
    });
}

// Property: an associated type resolves through the wiring and through an impl, also inside another
//   type, until none is left.
#[test]
fn an_associated_type_resolves_to_the_choice_of_its_owner() {
    check_resolved("Subject = <App as HasUnitType>::Unit", Some("u64"));
    check_resolved("Subject = <Bare as HasUnitType>::Unit", Some("Vec<u64>"));
    check_resolved(
        "Subject = Option<<App as HasUnitType>::Unit>",
        Some("Option<u64>"),
    );
}

// Property: a type without an associated type stands for itself, with its lifetimes erased.
#[test]
fn another_type_stands_for_itself() {
    check_resolved("Subject = Vec<u8>", Some("Vec<u8>"));
    check_resolved("Subject<T> = Vec<T>", Some("Vec<T>"));
    with_subject("", "Subject = &'static u8", |cx, ty, _| {
        let erased = cx.tcx.erase_and_anonymize_regions(ty);
        assert_ne!(erased, ty, "the type has a lifetime");
        assert_eq!(cx.resolve_projection(ty), Some(erased));
    });
}

// Property: an associated type that the program does not settle has no answer, also inside another
//   type.
#[test]
fn an_unsettled_associated_type_has_no_answer() {
    check_resolved("Subject<T: Iterator> = T::Item", None);
    check_resolved("Subject = <u8 as HasUnitType>::Unit", None);
    check_resolved("Subject = Vec<<u8 as HasUnitType>::Unit>", None);
    check_resolved("Subject<T: Iterator> = Vec<T::Item>", None);
}
