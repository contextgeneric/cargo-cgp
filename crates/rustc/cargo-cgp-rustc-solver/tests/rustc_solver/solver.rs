//! `CanCheckHolds` and `CanCheckHoldsUnder` on the compiler's context, and the question of whether
//! a requirement could hold for what a call leaves open.

use cargo_cgp_facts::{CanCheckHolds as _, CanCheckHoldsUnder as _};
use cargo_cgp_rustc_solver::{may_hold_for_some_unknown, overflows};
use cargo_cgp_rustc_testing::{definition_of, with_expanded_tcx};
use rustc_middle::ty::{self, Ty, Upcast as _};

use crate::rustc_solver::support::{ReaderCx, trait_named, with_subject};

/// The requirement that `ty` implements the trait named `trait_name`.
fn requirement<'tcx>(
    cx: ReaderCx<'tcx>,
    trait_name: &str,
    ty: Ty<'tcx>,
) -> ty::PolyTraitClause<'tcx> {
    let bound = ty::TraitRef::new(cx.tcx, trait_named(cx.tcx, trait_name), [ty]);
    ty::Binder::dummy(bound).upcast(cx.tcx)
}

/// Check whether the type of `alias` implements the trait named `trait_name` without any bound.
fn check_holds(trait_name: &str, alias: &str, expected: bool) {
    let items = "pub trait IsPriced {}\n\
                 impl IsPriced for u8 {}\n\
                 impl<T: IsPriced> IsPriced for Vec<T> {}\n\
                 impl IsPriced for &'static str {}\n\
                 pub trait Anything {}\n\
                 impl<T> Anything for T {}";
    with_subject(items, alias, |cx, ty, _| {
        // The tool asks about types without their lifetimes.
        let ty = cx.tcx.erase_and_anonymize_regions(ty);
        let holds = cx.holds(requirement(cx, trait_name, ty));
        assert_eq!(holds, expected, "`{alias}` for `{trait_name}`");
    });
}

// Property: a requirement holds exactly when the impls satisfy it, those that an impl needs in turn
//   included, whatever lifetime an impl asks for.
#[test]
fn a_requirement_holds_by_the_impls() {
    check_holds("IsPriced", "Subject = u8", true);
    check_holds("IsPriced", "Subject = Vec<Vec<u8>>", true);
    check_holds("IsPriced", "Subject = &'static str", true);
    check_holds("IsPriced", "Subject = String", false);
    check_holds("IsPriced", "Subject = Vec<String>", false);
}

// Property: a requirement on a type parameter holds only by an impl for every type.
#[test]
fn a_requirement_on_a_parameter_needs_an_impl_for_every_type() {
    check_holds("IsPriced", "Subject<T> = T", false);
    check_holds("IsPriced", "Subject<T> = Vec<T>", false);
    check_holds("Anything", "Subject<T> = Vec<T>", true);
}

// Property: the bounds of a definition, and those of the impl around a method, satisfy a
//   requirement on their parameter, and a bound of the method alone does not reach the impl.
#[test]
fn a_declared_bound_satisfies_a_requirement() {
    let items = "pub trait IsPriced {}\n\
                 pub trait IsSold {}\n\
                 pub trait IsLost {}\n\
                 pub struct Bag<T>(pub T);\n\
                 impl<T: IsPriced> Bag<T> { pub fn sell(&self) where T: IsSold {} }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let sell = cx
            .tcx
            .hir_body_owners()
            .map(|owner| owner.to_def_id())
            .find(|&owner| cx.tcx.item_name(owner).as_str() == "sell")
            .expect("the source declares the method `sell`");
        let bag = cx.tcx.parent(sell);
        let param = cx
            .tcx
            .type_of(bag)
            .instantiate_identity()
            .skip_norm_wip()
            .walk()
            .filter_map(|part| part.as_type())
            .find(|ty| matches!(ty.kind(), ty::Param(_)))
            .expect("`Bag` takes a parameter");
        for (trait_name, in_impl, in_method) in [
            ("IsPriced", true, true),
            ("IsSold", false, true),
            ("IsLost", false, false),
        ] {
            let bound = requirement(cx, trait_name, param);
            assert_eq!(
                cx.holds_under(bound, bag),
                in_impl,
                "`{trait_name}` in the impl"
            );
            assert_eq!(
                cx.holds_under(bound, sell),
                in_method,
                "`{trait_name}` in `sell`"
            );
            assert!(!cx.holds(bound), "`{trait_name}` without a bound");
        }
    });
}

// Property: a requirement on an open type itself may hold, also without any impl, and one on a type
//   around it may only when an impl could meet it. Either holds only by an impl for every type.
#[test]
fn a_requirement_on_an_open_type_may_hold_for_some_type() {
    let items = "pub trait IsPriced {}\n\
                 impl IsPriced for u8 {}\n\
                 impl<T: IsPriced> IsPriced for Vec<T> {}\n\
                 pub trait IsLost {}\n\
                 pub trait Anything {}\n\
                 impl<T> Anything for T {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let bound = ty::BoundVar::from_u32(0);
        let open = ty::PlaceholderType::new_anon(ty::UniverseIndex::ROOT, bound);
        let open = Ty::new_placeholder(cx.tcx, open);
        let inside = Ty::new_imm_ref(cx.tcx, cx.tcx.lifetimes.re_erased, open);
        for (trait_name, ty, may_hold, holds) in [
            ("IsPriced", open, true, false),
            ("IsPriced", inside, false, false),
            ("IsLost", open, true, false),
            ("IsLost", inside, false, false),
            ("Anything", inside, true, true),
        ] {
            let asked = requirement(cx, trait_name, ty);
            let found = may_hold_for_some_unknown(cx.tcx, asked);
            assert_eq!(found, may_hold, "`{trait_name}` of {ty} for some type");
            assert_eq!(cx.holds(asked), holds, "`{trait_name}` of {ty}");
        }
    });
}

// Property: the solver gives up on a requirement that leads to ever larger ones, in one branch or
//   in two. It answers one that holds, one that fails, and one that leads on without an end beside
//   a requirement that fails, whichever of the two comes first.
#[test]
fn a_requirement_overflows_when_nothing_answers_it() {
    let items = "pub trait IsPriced {}\n\
                 impl IsPriced for u8 {}\n\
                 impl<T: IsPriced> IsPriced for Vec<T> {}\n\
                 pub struct Grow<T>(pub T);\n\
                 impl<T> IsPriced for Grow<T> where Grow<Grow<T>>: IsPriced {}\n\
                 pub struct Fork<T>(pub T);\n\
                 impl<T> IsPriced for Fork<T>\n\
                 where Fork<Vec<T>>: IsPriced, Fork<Option<T>>: IsPriced {}\n\
                 pub struct Late<T>(pub T);\n\
                 impl<T> IsPriced for Late<T> where Late<Vec<T>>: IsPriced, T: IsPriced {}\n\
                 pub struct Soon<T>(pub T);\n\
                 impl<T> IsPriced for Soon<T> where T: IsPriced, Soon<Vec<T>>: IsPriced {}";
    for (alias, expected) in [
        ("Subject = Vec<Vec<u8>>", false),
        ("Subject = Vec<String>", false),
        ("Subject = Grow<u8>", true),
        ("Subject = Vec<Grow<u8>>", true),
        ("Subject = Fork<u8>", true),
        ("Subject = Late<String>", false),
        ("Subject = Soon<String>", false),
        ("Subject = Soon<u8>", true),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            let found = overflows(cx.tcx, requirement(cx, "IsPriced", ty));
            assert_eq!(found, expected, "{alias}");
        });
    }
}

// Property: the look-up of a key in a table where another entry's key does not resolve has no
//   answer when the key has an entry too, and holds when it has none. The unresolved key can stand
//   for the one that is asked for, so it is a second entry in the first case, and the only one in
//   the other. Without such an entry, the look-up holds exactly for a key with an entry, as it does
//   in another table.
#[test]
fn an_unresolved_key_stands_for_the_key_of_a_look_up() {
    let items = |lost: &str| {
        format!(
            "use cgp::prelude::*;
            #[cgp_component(Greeter)] pub trait CanGreet {{ fn greet(&self); }}
            #[cgp_component(Runner)] pub trait CanRun {{ fn run(&self); }}
            pub struct Greets;
            pub struct App;
            pub struct Shop;
            delegate_components! {{ App {{ {lost} GreeterComponent: Greets }} }}
            delegate_components! {{ Shop {{ GreeterComponent: Greets }} }}"
        )
    };
    let (wired, unwired) = ("GreeterComponent", "RunnerComponent");
    let lost = "LostComponent: Greets,";
    let (holds, fails, open) = ((true, false), (false, false), (false, true));
    for (lost, table, key, answer) in [
        ("", "App", wired, holds),
        ("", "App", unwired, fails),
        (lost, "App", wired, open),
        (lost, "App", unwired, holds),
        (lost, "Shop", wired, holds),
        (lost, "Shop", unwired, fails),
    ] {
        with_expanded_tcx(&items(lost), |tcx| {
            let ty = |name| {
                let of_item = tcx.type_of(definition_of(tcx, name));
                of_item.instantiate_identity().skip_norm_wip()
            };
            let trait_did = trait_named(tcx, "DelegateComponent");
            let bound = ty::TraitRef::new(tcx, trait_did, [ty(table), ty(key)]);
            let look_up: ty::PolyTraitClause<'_> = ty::Binder::dummy(bound).upcast(tcx);
            let found = (ReaderCx { tcx }.holds(look_up), overflows(tcx, look_up));
            assert_eq!(found, answer, "`{key}` of `{table}` beside `{lost}`");
        });
    }
}
