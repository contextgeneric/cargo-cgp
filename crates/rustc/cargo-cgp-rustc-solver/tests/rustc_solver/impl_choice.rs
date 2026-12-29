//! The impl that a requirement is read through, where the headers of several unify with it.

use cargo_cgp_rustc_solver::matched_impl;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::def_id::DefId;

use crate::rustc_solver::support::{obligation, with_subject};

/// `Local` is neither `Copy` nor `IsWired`, and has no `Unit`. Nothing is `IsWired`.
const TYPES: &str = "pub struct Local;\n\
                     pub struct Other;\n\
                     pub struct Store;\n\
                     pub struct Pack<T>(pub T);\n\
                     pub struct Open<T>(pub T);\n\
                     pub trait IsWired {}\n\
                     pub trait HasUnit { type Unit; }\n\
                     impl HasUnit for Other { type Unit = Local; }\n\
                     pub trait IsKept<T> {}\n";

/// The order of `impls`, by index, in each way that they can be written one after the other.
fn orders(count: usize) -> Vec<Vec<usize>> {
    let Some(last) = count.checked_sub(1) else {
        return vec![Vec::new()];
    };
    let shorter = orders(last);
    let insert = |order: &Vec<usize>, place: usize| {
        let mut order = order.clone();
        order.insert(place, last);
        order
    };
    let longer = shorter
        .iter()
        .flat_map(|order| (0..=last).map(move |place| insert(order, place)));
    longer.collect()
}

/// The header of an impl, as the program writes it.
fn header(tcx: TyCtxt<'_>, impl_did: DefId) -> String {
    let source_map = tcx.sess.source_map();
    source_map.span_to_snippet(tcx.def_span(impl_did)).unwrap()
}

/// Give `check` the headers of `impls` in each order of the program, with the header of the impl
/// that is chosen there for `IsKept` over the two types of the tuple `types`.
fn in_each_order(impls: &[&str], types: &str, check: impl Fn(&[&str], Option<String>) + Sync) {
    for order in orders(impls.len()) {
        let written: Vec<&str> = order.iter().map(|&index| impls[index]).collect();
        let bodies = written.iter().map(|header| format!("{header} {{}}\n"));
        let program = format!("{TYPES}{}", bodies.collect::<String>());
        with_subject(&program, &format!("Subject = ({types})"), |cx, tuple, _| {
            let kept = obligation(cx, "IsKept", tuple.tuple_fields());
            let found = matched_impl(cx.tcx, ty::Binder::dummy(kept));
            check(&written, found.map(|impl_did| header(cx.tcx, impl_did)));
        });
    }
}

/// Check, for each order of `impls`, the header of the impl that is chosen for `IsKept` over the
/// two types of the tuple `types`. `expected` has the headers in their order in the program.
fn check_choice(impls: &[&str], types: &str, expected: impl Fn(&[&str]) -> Option<String> + Sync) {
    in_each_order(impls, types, |written, found| {
        assert_eq!(found, expected(written), "`{types}` with {written:?}");
    });
}

// Property: of the impls whose headers unify with the requirement, the one is chosen whose header
//   is an instance of every other one, in any order of definition. Rust accepts each group here,
//   since a bound of the more general impl fails for the types that both cover.
#[test]
fn the_most_special_header_is_chosen_in_any_order() {
    let nested = [
        "impl<T: Copy> IsKept<T> for Store",
        "impl<T: Copy> IsKept<Pack<T>> for Store",
        "impl IsKept<Pack<Local>> for Store",
    ];
    for (types, chosen) in [
        ("Store, Local", 0),
        ("Store, Pack<Other>", 1),
        ("Store, Pack<Local>", 2),
    ] {
        check_choice(&nested, types, |_| Some(nested[chosen].to_owned()));
    }
    // The delegation blanket of a provider has a parameter for `Self`.
    let provider = [
        "impl<P: IsWired, T> IsKept<T> for P",
        "impl<T: Copy> IsKept<T> for Store",
        "impl IsKept<Local> for Store",
    ];
    for (types, chosen) in [("Other, Local", 0), ("Store, u8", 1), ("Store, Local", 2)] {
        check_choice(&provider, types, |_| Some(provider[chosen].to_owned()));
    }
    check_choice(&nested, "Other, Local", |_| None);
}

// Concern: an associated type in a header could hide that the header is an instance of another.
// Handled: a settled one is compared as its type, and one that a parameter decides takes any type.
#[test]
fn a_header_with_an_associated_type_is_compared_by_its_type() {
    let settled = [
        "impl<T: Copy> IsKept<T> for Store",
        "impl IsKept<<Other as HasUnit>::Unit> for Store",
    ];
    check_choice(&settled, "Store, Local", |_| Some(settled[1].to_owned()));
    let open = [
        "impl<T: HasUnit> IsKept<T::Unit> for Open<T>",
        "impl IsKept<Local> for Open<Local>",
    ];
    check_choice(&open, "Open<Local>, Local", |_| Some(open[1].to_owned()));
}

// Concern: Rust accepts two impls of which neither header is an instance of the other.
// Handled: one for a type with a name comes before a blanket one, and otherwise the first that the
//   program defines is taken.
#[test]
fn headers_that_cannot_be_compared_keep_an_order() {
    let crossed = [
        "impl<T: Copy> IsKept<(T, Local)> for Store",
        "impl<T: Copy> IsKept<(Other, T)> for Store",
    ];
    check_choice(&crossed, "Store, (Other, Local)", |written| {
        Some(written[0].to_owned())
    });
    let blanket = [
        "impl<P: IsWired> IsKept<Local> for P",
        "impl<T> IsKept<T> for Store",
    ];
    check_choice(&blanket, "Store, Local", |_| Some(blanket[1].to_owned()));
}

// Property: an impl is never chosen beside one with a more special header, also where a third impl
//   can be compared with neither.
#[test]
fn a_third_impl_does_not_bring_a_general_one_back() {
    let general = "impl<T: Copy, U: Copy> IsKept<(Other, T, U)> for Store";
    let impls = [
        "impl<T: Copy> IsKept<(T, Local, Local)> for Store",
        general,
        "impl<T: Copy> IsKept<(Other, T, Local)> for Store",
    ];
    in_each_order(&impls, "Store, (Other, Local, Local)", |written, found| {
        let found = found.expect("an impl matches");
        assert_ne!(found, general, "{written:?}");
    });
}
