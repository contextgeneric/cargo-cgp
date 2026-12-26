//! What the step of a dispatch walk adds to the paths below it.

use crate::walk::fact_cx::TestTy::{Named, Open, Variants};
use crate::walk::fact_cx::{TestBound, TestFactCx, TestTy, bound, program};
use crate::walk::shop::{APP, field, paths, walk};

/// The step of a walk that tries `first`, a variant with its payload.
fn step(name: &'static str, payload: &'static str) -> TestBound {
    bound("AreaWalk", Variants(name, payload), &[])
}

/// The impls of a dispatch: a step needs the area of its variant's payload, and then the next
/// step. The variants are `Round`, `Square`, and `Empty`, in this order, and `Empty` has no
/// payload. The area of a payload needs a trait of `App` for the empty list.
fn dispatch(node: TestBound) -> Option<Vec<TestBound>> {
    let area = |payload| bound("HasArea", Named(payload), &[]);
    if node.trait_name == "HasArea" {
        return Some(vec![bound("HasUnit", APP, &[Named("Nil")])]);
    }
    if node.trait_name == "HasUnit" {
        return Some(vec![field("unit")]);
    }
    match node.ty {
        Variants("Round", payload) => Some(vec![area(payload), step("Square", "Square")]),
        Variants("Square", payload) => Some(vec![area(payload), step("Empty", "Nil")]),
        Variants("Empty", payload) => Some(vec![area(payload)]),
        _ => None,
    }
}

// Property: a path below a walk's step names the variant whose own bound fails, and no variant
//   that the walk tried before it. Below a fieldless variant, the cause names the variant, and each
//   hop has its empty lists as the `Nil` of the payload. Below another variant they stay.
#[test]
fn a_path_names_the_variant_whose_bound_fails() {
    let circle: TestTy = Named("Circle");
    let cx = TestFactCx {
        holding: vec![bound("HasArea", circle, &[])],
        ..program(dispatch)
    };
    let found = paths(&walk(&cx, step("Round", "Circle")));
    let unit = "HasField<unit> of App";
    let square = [
        "area to Square",
        "HasArea of Square",
        "HasUnit<Product![]> of App",
        unit,
    ];
    let empty = [
        "area to Empty",
        "HasArea of Nil",
        "HasUnit<Nil> of App",
        unit,
    ];
    assert_eq!(found, [square, empty]);
    let result = walk(&cx, step("Round", "Circle"));
    let leaves: Vec<_> = result.causes.iter().map(|cause| &*cause.leaf).collect();
    assert_eq!(leaves, [unit, "HasField<unit> of App for Empty"]);
}

// Property: a step whose cause is an associated type of its own names its variant too, and any
//   other node with such a cause names none.
#[test]
fn a_step_names_its_variant_for_its_own_cause() {
    let area = bound("HasArea", APP, &[]);
    for (node, path) in [
        (
            step("Round", "Circle"),
            vec!["area to Round", "HasArea of App is no u8"],
        ),
        (
            bound("CanGreet", APP, &[]),
            vec!["CanGreet of App", "HasArea of App is no u8"],
        ),
    ] {
        let cx = TestFactCx {
            mismatches: vec![(node, area)],
            ..program(|_| Some(Vec::new()))
        };
        assert_eq!(paths(&walk(&cx, node)), [path]);
    }
}

// Property: an enum inside a variant leads on to its own walk, where the first variant is known,
//   and so to the payload that lacks the trait. Where it is not, the enum is the cause.
#[test]
fn an_enum_in_a_variant_leads_to_its_own_walk() {
    let below = |first: TestTy| {
        let walk_of_inner = bound("AreaWalk", first, &[]);
        let cx = TestFactCx {
            impls: |node| match (node.trait_name, node.ty) {
                ("AreaWalk", Variants(_, payload)) => {
                    Some(vec![bound("HasArea", Named(payload), &[])])
                }
                ("HasArea", Named("Known")) => Some(vec![step("Square", "Square")]),
                ("HasArea", Named("Unknown")) => Some(vec![bound("AreaWalk", Open, &[])]),
                _ => None,
            },
            ..program(dispatch)
        };
        paths(&walk(&cx, walk_of_inner))
    };
    assert_eq!(
        below(Variants("Group", "Known")),
        [[
            "area to Group",
            "HasArea of Known",
            "area to Square",
            "HasArea of Square"
        ]]
    );
    assert_eq!(
        below(Variants("Group", "Unknown")),
        [["area to Group", "HasArea of Unknown"]]
    );
}
