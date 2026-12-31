//! What a node of the walk goes into, and what it ends in.

use cargo_cgp_walk::{
    CanFindMissingWiring as _, CanSelectChildren as _, CanWalk as _, KnownLoops, NodeStep, WalkEnd,
};

use crate::walk::fact_cx::TestTy::{Named, Open, Pair};
use crate::walk::fact_cx::{Impls, TestBound, TestFactCx, TestTy, bound, program, text};
use crate::walk::shop::{APP, causes, field, paths, shop, shown, walk};

const PLAIN: TestTy = Named("Plain");

/// The obligation that the provider `ShowAll` shows a `u8` on `App`.
fn provider() -> TestBound {
    bound("Shower", Named("ShowAll"), &[APP, Named("u8")])
}

/// The look-up of `key` in the table of `owner`.
fn look_up(owner: TestTy, key: &'static str) -> TestBound {
    bound("DelegateComponent", owner, &[Named(key)])
}

// Property: a requirement whose impl needs nothing that fails leads to no cause, and the walk of
//   it is complete.
#[test]
fn a_requirement_that_holds_has_no_cause() {
    let result = walk(&program(shop), shown(Named("Held")));
    assert!(result.causes.is_empty() && result.end == WalkEnd::Complete);
    let cx = TestFactCx {
        holding: vec![bound("HasName", APP, &[])],
        ..program(shop)
    };
    let result = walk(&cx, shown(Named("Named")));
    assert!(result.causes.is_empty() && result.end == WalkEnd::Complete);
}

// Property: a path holds the hop of each node that has one, from the seed to the cause.
#[test]
fn a_path_leads_from_the_seed_to_the_cause() {
    let result = walk(&program(shop), shown(Named("Named")));
    let path = [
        "CanShow<Named> of App",
        "Shower<App, Named> of ShowAll",
        "HasName of App",
        "HasField<name> of App",
    ];
    assert_eq!(paths(&result), [path]);
}

// Property: a requirement without an impl is itself the cause. At the seed it has its own hop, and
//   below it none, since the hop would repeat the cause.
#[test]
fn a_requirement_without_an_impl_is_the_cause() {
    let cx = program(shop);
    let node = bound("CanGreet", APP, &[]);
    let cause = "CanGreet of App";
    assert_eq!(paths(&walk(&cx, node)), [[cause, cause]]);
    let below = cx.resolve_node(
        node,
        Some(shown(PLAIN)),
        APP,
        &[shown(PLAIN)],
        1,
        &mut KnownLoops::default(),
    );
    assert_eq!(paths(&below), [[cause]]);
}

// Property: a requirement that is a dead-end of the routing, or for which no case has a cause, is
//   left out, one of an associated type alike. The causes beside it stay, and nothing is cut.
#[test]
fn a_requirement_that_is_no_cause_is_left_out() {
    let unit = bound("HasUnit", APP, &[]);
    let left_out = vec![field("name"), unit];
    let (name, size) = ("HasField<name> of App", "HasField<size> of App");
    for (dead_ends, unclaimed, of_pair, of_held) in [
        (
            vec![],
            vec![],
            vec![name, size],
            vec!["HasUnit of App is no u8"],
        ),
        (left_out.clone(), vec![], vec![size], vec![]),
        (vec![], left_out, vec![size], vec![]),
    ] {
        let cx = TestFactCx {
            dead_ends,
            unclaimed,
            mismatches: vec![(shown(Named("Held")), unit)],
            ..program(shop)
        };
        let result = walk(&cx, shown(Pair("Named", "Spare")));
        assert_eq!(causes(&result), of_pair);
        assert_eq!(result.end, WalkEnd::Complete);
        let cx = TestFactCx {
            holding: vec![bound("Shower", APP, &[APP, Named("Held")])],
            ..cx
        };
        let result = walk(&cx, shown(Named("Held")));
        assert_eq!(causes(&result), of_held);
        assert_eq!(result.end, WalkEnd::Complete);
    }
}

// Property: a cause on a type that the call leaves open is left out, a requirement and the
//   requirement of an associated type alike, and the causes beside it stay.
#[test]
fn a_cause_on_an_open_type_is_left_out() {
    let impls: Impls = |node| {
        (node == provider()).then(|| vec![bound("Clone", Open, &[]), bound("HasName", APP, &[])])
    };
    let result = walk(&program(impls), provider());
    assert_eq!(causes(&result), ["HasName of App"]);
    for (owner, found) in [(APP, 1), (Open, 0), (TestTy::Error, 0)] {
        let cx = TestFactCx {
            mismatches: vec![(provider(), bound("HasUnit", owner, &[]))],
            ..program(|node| (node == provider()).then(Vec::new))
        };
        assert_eq!(walk(&cx, provider()).causes.len(), found, "{owner:?}");
    }
}

// Property: an associated type of another type is a cause whether every trait that the impl asks
//   for is there or not, and comes after the causes of a missing one. It ends a path of its own
//   below the node's hop, and the result went through the obligation of that type, so it is not
//   used again below that one.
#[test]
fn another_associated_type_is_a_cause_beside_a_missing_trait() {
    let unit = bound("HasUnit", APP, &[]);
    let impls: Impls = |node| (node == provider()).then(|| vec![bound("HasName", APP, &[])]);
    let cx = |holding| TestFactCx {
        holding,
        mismatches: vec![(provider(), unit)],
        ..program(impls)
    };
    let hop = "Shower<App, u8> of ShowAll";
    let missing = [hop, "HasName of App"];
    let mistyped = [hop, "HasUnit of App is no u8"];
    let name = bound("HasName", APP, &[]);
    for (holding, expected) in [
        (Vec::new(), vec![missing, mistyped]),
        (vec![name], vec![mistyped]),
    ] {
        let holds_name = !holding.is_empty();
        let result = walk(&cx(holding), provider());
        assert_eq!(paths(&result), expected);
        assert_eq!(result.end, WalkEnd::Complete);
        assert!(
            [unit, provider()]
                .iter()
                .all(|node| result.reachable.contains(node))
        );
        assert_eq!(result.reachable.contains(&name), !holds_name);
    }
}

// Property: a cause of the node's own beside a loop below it is reported, and the result still
//   counts as cut, so it is not kept.
#[test]
fn an_associated_type_beside_a_loop_is_a_cause() {
    let node = shown(Named("Loop"));
    let shower = bound("Shower", Named("ShowAll"), &[APP, Named("Loop")]);
    let cx = TestFactCx {
        mismatches: vec![(shower, bound("HasUnit", APP, &[]))],
        ..program(shop)
    };
    let result = walk(&cx, node);
    assert_eq!(causes(&result), ["HasUnit of App is no u8"]);
    assert!(matches!(result.end, WalkEnd::Cut(_)));
}

// Property: a look-up on the context without an entry is the missing entry exactly when the
//   compiler says that it does not hold. One without an answer has no cause, and nothing is cut.
//   The causes beside it stay.
// Concern: a key of the table that does not resolve can stand for any key, so the compiler finds
//   two entries for a key that is wired. The tool said that such a component is not wired.
// Handled: the walk asks whether the answer is open before it reports the entry.
// Relies on: the tests of `overflows` on the compiler, for a table with such a key.
#[test]
fn a_look_up_without_an_answer_is_no_missing_entry() {
    let entry = look_up(APP, "Greeter");
    let impls: Impls = |node| {
        (node == provider()).then(|| vec![look_up(APP, "Greeter"), bound("HasName", APP, &[])])
    };
    let missing = "DelegateComponent<Greeter> of App";
    let closed: fn(TestBound) -> bool = |_| false;
    let open: fn(TestBound) -> bool = |node| node == look_up(APP, "Greeter");
    for (overflowing, of_entry, beside) in [
        (closed, vec![missing], vec![missing, "HasName of App"]),
        (open, vec![], vec!["HasName of App"]),
    ] {
        let cx = TestFactCx {
            overflowing,
            ..program(impls)
        };
        let result = walk(&cx, entry);
        assert_eq!(causes(&result), of_entry);
        assert_eq!(result.end, WalkEnd::Complete);
        assert_eq!(causes(&walk(&cx, provider())), beside);
    }
}

// Property: an entry that forwards its key to another table requires no associated type, so the
//   look-ups that fail there are the only causes.
#[test]
fn a_forwarding_entry_has_no_associated_type_of_its_own() {
    let forwarded = look_up(APP, "Forwarded");
    let cx = TestFactCx {
        mismatches: vec![(forwarded, bound("HasUnit", APP, &[]))],
        ..program(|node| {
            let entry = look_up(Named("Table"), "Forwarded");
            (node == look_up(APP, "Forwarded")).then(|| vec![entry])
        })
    };
    let cause = "DelegateComponent<Forwarded> of Table";
    assert_eq!(causes(&walk(&cx, forwarded)), [cause]);
}

// Property: where nothing but a check of CGP's macros fails, a cause of that check comes before an
//   associated type, and a check without one leaves the associated type.
#[test]
fn a_failed_check_is_the_cause_where_nothing_else_fails() {
    let impls: Impls = |node| (node == provider()).then(|| vec![bound("IsProviderFor", APP, &[])]);
    for (hand_wired, cause) in [
        (vec![APP], "App is wired by hand"),
        (Vec::new(), "HasUnit of App is no u8"),
    ] {
        let cx = TestFactCx {
            hand_wired,
            mismatches: vec![(provider(), bound("HasUnit", APP, &[]))],
            ..program(impls)
        };
        assert_eq!(causes(&walk(&cx, provider())), [cause]);
    }
    // A bound that fails beside the check is what the walk follows.
    let cx = TestFactCx {
        hand_wired: vec![APP],
        ..program(|node| {
            (node == provider())
                .then(|| vec![bound("IsProviderFor", APP, &[]), bound("HasName", APP, &[])])
        })
    };
    assert_eq!(causes(&walk(&cx, provider())), ["HasName of App"]);
}

// Property: for all clauses that change a field, the walk goes into the read of the field in place
//   of the clause exactly when the read does not hold, on the context and on another type alike. A
//   clause that reads the same field beside it is the same one, and any other clause stays.
// Concern: the blanket impl for `DerefMut` fits every type, so a type without the field seems to
//   lack `DerefMut`. A context that gives the field through `Deref` does lack it.
// Handled: the walk asks for the read, and leaves the clause alone where it holds.
#[test]
fn a_change_of_a_missing_field_is_a_read_of_it() {
    let change = |owner| bound("HasFieldMut", owner, &[Named("name")]);
    let read = |owner| bound("HasField", owner, &[Named("name")]);
    let other = bound("HasSize", APP, &[]);
    for owner in [APP, PLAIN] {
        for (holding, failing, expected) in [
            (vec![], vec![change(owner)], vec![read(owner)]),
            (vec![read(owner)], vec![change(owner)], vec![change(owner)]),
            (
                vec![],
                vec![change(owner), other, read(owner)],
                vec![read(owner), other],
            ),
            (vec![], vec![read(owner), change(owner)], vec![read(owner)]),
            (vec![], vec![other], vec![other]),
        ] {
            let cx = TestFactCx {
                holding,
                ..program(|_| None)
            };
            assert_eq!(cx.unmet_clauses(&failing), expected, "{failing:?}");
        }
    }
    let cx = program(|node| {
        (node == provider()).then(|| vec![bound("HasFieldMut", APP, &[Named("name")])])
    });
    assert_eq!(causes(&walk(&cx, provider())), ["HasField<name> of App"]);
}

// Property: a requirement that is a cause itself ends the path there, before what its impl lacks
//   is followed, also where no derive would apply.
#[test]
fn a_requirement_can_be_a_cause_itself() {
    let cx = TestFactCx {
        own_causes: vec![provider()],
        ..program(|node| {
            let owner = Named("ShowAll");
            (node == provider()).then(|| vec![bound("HasExtractor", owner, &[])])
        })
    };
    let path = [
        "Shower<App, u8> of ShowAll",
        "Shower<App, u8> of ShowAll itself",
    ];
    assert_eq!(paths(&walk(&cx, provider())), [path]);
}

// Property: a look-up that the context misses is the cause, by the key that an entry could have,
//   whatever impl fits it. With an entry that forwards the key to other tables, the look-ups that
//   fail there are the causes, and one on the context itself is not among them.
#[test]
fn a_missing_entry_is_the_cause_unless_another_table_lacks_it() {
    let impls: Impls = |node| match (node.trait_name, node.args[0]) {
        ("DelegateComponent", Some(Named("Joined"))) => Some(vec![bound("ConcatPath", APP, &[])]),
        ("DelegateComponent", Some(Named("Forwarded"))) if node.ty == APP => Some(vec![
            look_up(APP, "Other"),
            look_up(Named("Table"), "Held"),
            look_up(Named("Table"), "Forwarded"),
        ]),
        _ => None,
    };
    let cx = TestFactCx {
        trimmed: vec![(look_up(APP, "Open"), look_up(APP, "Trimmed"))],
        holding: vec![look_up(Named("Table"), "Held")],
        ..program(impls)
    };
    for (key, cause) in [
        ("Missing", "DelegateComponent<Missing> of App"),
        ("Joined", "DelegateComponent<Joined> of App"),
        ("Open", "DelegateComponent<Trimmed> of App"),
        ("Forwarded", "DelegateComponent<Forwarded> of Table"),
    ] {
        assert_eq!(causes(&walk(&cx, look_up(APP, key))), [cause], "{key}");
    }
    for node in [look_up(PLAIN, "Open"), bound("HasName", APP, &[])] {
        assert_eq!(cx.missing_context_wiring(node, APP), None, "{node:?}");
    }
}

// Property: a provider whose impl names the consumer trait is followed into the bounds of that impl
//   that fail and into its associated type, and is itself the cause when all is right there. A
//   check of CGP's macros counts for nothing among those bounds.
#[test]
fn a_misdirected_provider_is_followed_into_its_impl() {
    let name = bound("HasName", APP, &[]);
    let check = bound("IsProviderFor", APP, &[]);
    let unit = bound("HasUnit", APP, &[]);
    let (missing, mistyped) = ("HasName of App", "HasUnit of App is no u8");
    for (bounds, mismatches, expected) in [
        (
            vec![check, name],
            vec![(provider(), unit)],
            vec![missing, mistyped],
        ),
        (vec![check, name], vec![], vec![missing]),
        (vec![check], vec![(provider(), unit)], vec![mistyped]),
        (vec![check], vec![], vec!["Shower<App, u8> of ShowAll"]),
    ] {
        let cx = TestFactCx {
            misdirected: vec![(provider(), bounds)],
            mismatches,
            ..program(|_| None)
        };
        let result = walk(&cx, provider());
        assert_eq!(causes(&result), expected);
        for path in paths(&result) {
            assert_eq!(path.len(), 2, "the provider has its hop: {path:?}");
        }
    }
}

/// What `step` does: the requirements that it goes into, or the causes that it ends in.
fn outcome(step: NodeStep<TestFactCx>) -> Result<Vec<TestBound>, Vec<String>> {
    match step {
        NodeStep::<TestFactCx>::Descend(children)
        | NodeStep::<TestFactCx>::DescendBeside(children, _) => Ok(children),
        NodeStep::<TestFactCx>::Terminal(end) | NodeStep::<TestFactCx>::Complete(end) => {
            Err(causes(&end).into_iter().map(str::to_owned).collect())
        }
    }
}

// Property: a requirement on another type leads to each unmet clause of an impl that names the form
//   of the type, and is the cause where such an impl leaves none. A look-up in a namespace is the
//   cause itself, also where the entry comes from a loop over another one.
// Property: an associated type of any trait that such an impl requires to be another one is a cause
//   beside those clauses.
#[test]
fn an_impl_for_the_type_leads_to_every_clause() {
    let node = bound("IsPriced", PLAIN, &[]);
    let looked_up = bound("ShopNamespace", PLAIN, &[Named("Table")]);
    let cx = TestFactCx {
        for_types: vec![node, looked_up],
        ..program(|_| None)
    };
    let follow = |at, bounds| outcome(cx.followable_children(at, None, APP, at, bounds));
    let clauses = vec![
        bound("Clone", Named("Spare"), &[]),
        bound("HasBuilder", PLAIN, &[]),
        bound("HasName", APP, &[]),
        bound("HasField", Named("Kind"), &[Named("price")]),
    ];
    assert_eq!(follow(node, clauses.clone()), Ok(clauses.clone()));
    let itself = |cause: &str| Err(vec![cause.to_owned()]);
    assert_eq!(follow(node, Vec::new()), itself("IsPriced of Plain"));
    let registered = vec![bound("DefaultImpls1", Named("Spare"), &[])];
    let cause = itself("ShopNamespace<Table> of Plain");
    assert_eq!(follow(looked_up, registered), cause);
    let cx = TestFactCx {
        mismatches: vec![(node, bound("HasUnit", Named("Spare"), &[]))],
        ..cx
    };
    let NodeStep::<TestFactCx>::DescendBeside(children, own) =
        cx.followable_children(node, None, APP, node, clauses.clone())
    else {
        panic!("the clauses and the mismatch are both followed");
    };
    assert_eq!(children, clauses);
    assert_eq!(causes(&own), ["HasUnit of Spare is no u8"]);
}

// Property: a requirement on another type, met by a blanket impl alone, leads on to the same trait,
//   to what belongs to the context, and to a field of the type itself. A provider for another
//   context, a field of a third type, another data trait, and any other bound are not followed. A
//   requirement that leads to none of the first kinds is itself the cause.
#[test]
fn a_requirement_on_another_type_leads_to_the_context_alone() {
    let node = bound("IsPriced", PLAIN, &[]);
    let followed = [
        bound("IsPriced", Named("Kind"), &[]),
        bound("HasName", APP, &[]),
        provider(),
        bound("HasField", PLAIN, &[Named("price")]),
        look_up(Named("Table"), "u8"),
    ];
    let left = [
        bound("HasField", Named("Spare"), &[Named("price")]),
        bound("Shower", Named("ShowAll"), &[Named("()"), Named("u8")]),
        bound("HasBuilder", PLAIN, &[]),
        bound("Clone", PLAIN, &[]),
    ];
    let cx = program(|_| None);
    let follow = |bounds| outcome(cx.followable_children(node, None, APP, node, bounds));
    let both = std::iter::zip(followed, left.into_iter().cycle());
    let mixed = both.flat_map(|(one, other)| [other, one]).collect();
    assert_eq!(follow(mixed), Ok(followed.to_vec()));
    let cause = vec!["IsPriced of Plain".to_owned()];
    assert_eq!(follow(left.to_vec()), Err(cause));
}

// Property: a field of the type itself that is of another type is a cause, alone or beside what the
//   requirement leads to. Any other associated type leaves the requirement as the cause.
#[test]
fn a_mistyped_field_of_the_type_itself_is_a_cause() {
    let node = bound("IsPriced", PLAIN, &[]);
    let price = |owner| bound("HasField", owner, &[Named("price")]);
    let name = bound("HasName", APP, &[]);
    let itself = "IsPriced of Plain";
    for (required, expected) in [
        (price(PLAIN), "HasField<price> of Plain is no u8"),
        (price(Named("Spare")), itself),
        (bound("HasUnit", PLAIN, &[]), itself),
    ] {
        let cx = TestFactCx {
            mismatches: vec![(node, required)],
            ..program(|_| None)
        };
        let follow = |bounds| cx.followable_children(node, None, APP, node, bounds);
        assert_eq!(outcome(follow(Vec::new())), Err(vec![expected.to_owned()]));
        let beside = match follow(vec![name]) {
            NodeStep::<TestFactCx>::DescendBeside(children, own) => {
                assert_eq!(children, [name]);
                causes(&own).concat()
            }
            other => {
                assert_eq!(outcome(other), Ok(vec![name]));
                itself.to_owned()
            }
        };
        assert_eq!(beside, expected);
    }
}

// Property: a type that can have no field, as an enum, keeps the requirement as the cause, whether
//   a field of it is missing or of another type.
#[test]
fn a_type_without_fields_keeps_its_requirement() {
    for owner in [Named("Kind"), Named("u8")] {
        let node = bound("IsPriced", owner, &[]);
        let price = bound("HasField", owner, &[Named("price")]);
        let cause = vec![format!("{} of {}", node.trait_name, text(owner))];
        for (mismatches, bounds) in [(vec![], vec![price]), (vec![(node, price)], vec![])] {
            let cx = TestFactCx {
                mismatches,
                ..program(|_| None)
            };
            let step = cx.followable_children(node, None, APP, node, bounds);
            assert_eq!(outcome(step), Err(cause.clone()));
        }
    }
}

// Property: an impl is of no use to a type exactly when it asks that type itself for a data trait
//   whose derive the type cannot have.
#[test]
fn an_impl_is_of_no_use_where_no_derive_applies() {
    let kind = Named("Kind");
    let cx = program(|_| None);
    let bounds = [
        bound("HasExtractor", PLAIN, &[]),
        bound("HasBuilder", PLAIN, &[]),
        bound("HasExtractor", kind, &[]),
        bound("HasBuilder", kind, &[]),
        bound("Clone", PLAIN, &[]),
    ];
    for (at, on_plain, on_kind) in [
        (0, true, false),
        (1, false, false),
        (2, false, false),
        (3, false, true),
        (4, false, false),
    ] {
        let useless = |ty| cx.needs_underivable_data_trait(ty, &bounds[at..=at]);
        assert_eq!((useless(PLAIN), useless(kind)), (on_plain, on_kind), "{at}");
    }
    assert!(cx.needs_underivable_data_trait(PLAIN, &bounds));
    assert!(!cx.needs_underivable_data_trait(PLAIN, &[]));
}

// Property: a requirement whose impl is of no use to its type is the cause below the seed, and at
//   the seed there is none. A data operation is followed into its impl all the same.
#[test]
fn an_impl_of_no_use_is_not_followed() {
    let cx = program(|node| {
        ["HasArea", "CanUpcast"]
            .contains(&node.trait_name)
            .then(|| vec![bound("HasExtractor", PLAIN, &[])])
    });
    let area = bound("HasArea", PLAIN, &[]);
    let cause = vec!["HasArea of Plain".to_owned()];
    let select = |node, parent| outcome(cx.select_children(node, parent, APP, node));
    assert_eq!(select(area, None), Err(Vec::new()));
    assert_eq!(select(area, Some(provider())), Err(cause));
    let upcast = bound("CanUpcast", PLAIN, &[]);
    let extractor = bound("HasExtractor", PLAIN, &[]);
    assert_eq!(select(upcast, None), Ok(vec![extractor]));
}
