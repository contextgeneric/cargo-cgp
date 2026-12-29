//! Tests for the choice of the conflict that two carets are about, over a program given as lists.
//!
//! The fixtures under `tests/ui/wiring/conflicting-wiring/` pin the facts that the compiler gives.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::Claim;
use cargo_cgp_wiring_conflicts::{
    ClassifyWiringConflict as _, ConflictTrait, DuplicateRedirect, DuplicateWiring,
    MultipleNamespaces, OverlappingWiring, RedirectCollision, WiringConflict, conflict_trait_of,
};
use cargo_cgp_wiring_key::WiringKey;

use crate::wiring_conflicts::conflict_cx::{AREA, ConflictCx, EVERY_KEY, UNWORDED_KEY};
use crate::wiring_conflicts::fact_cx::{TestSpan, bytes};

/// A component's key.
const GREETER: &str = "GreeterComponent";
/// The place of the earlier entry of a pair, which rustc labels.
const FIRST: ByteRange = ByteRange { lo: 10, hi: 20 };
/// The place of the later entry of a pair, which has the caret.
const LATER: ByteRange = ByteRange { lo: 30, hi: 40 };

/// The span of `range`.
fn span(range: ByteRange) -> TestSpan {
    TestSpan {
        range,
        from_cgp_macro: true,
        call: 0,
    }
}

/// The decision on an error about `conflict_trait` at [`LATER`], with rustc's labels on `labels`
/// and a message that names no type.
fn decide(
    cx: &ConflictCx,
    conflict_trait: ConflictTrait,
    labels: &[ByteRange],
) -> Option<Claim<WiringConflict>> {
    let labels: Vec<TestSpan> = labels.iter().copied().map(span).collect();
    cx.classify_wiring_conflict(conflict_trait, span(LATER), &labels, None)
}

/// The conflict of a pair of entries at [`FIRST`] and [`LATER`], when the decision gives one.
fn conflict(cx: &ConflictCx, conflict_trait: ConflictTrait) -> Option<WiringConflict> {
    match decide(cx, conflict_trait, &[LATER, FIRST])? {
        Claim::Take(conflict) => Some(conflict),
        Claim::Drop => panic!("a conflict of entries is reworded"),
    }
}

/// An entry as its key and what it maps the key to.
type Entry = (&'static str, &'static str);

/// `App` with the entries `first` and `later`.
fn table(first: Entry, later: Entry) -> ConflictCx {
    ConflictCx::default()
        .with_entry("First", "App", first, FIRST)
        .with_entry("Later", "App", later, LATER)
}

/// `AppNamespace` with the entries `first` and `later`.
fn namespace(first: Entry, later: Entry) -> ConflictCx {
    ConflictCx::default()
        .with_registration("First", "AppNamespace", first, FIRST)
        .with_registration("Later", "AppNamespace", later, LATER)
}

/// Both kinds of pair with the entries `first` and `later`, each with the trait that rustc names
/// and with what the conflict is reported on.
fn pairs(first: Entry, later: Entry) -> [(ConflictCx, ConflictTrait, String); 2] {
    [
        (
            table(first, later),
            ConflictTrait::Delegate,
            "App".to_owned(),
        ),
        (
            namespace(first, later),
            ConflictTrait::Other,
            "AppNamespace".to_owned(),
        ),
    ]
}

/// The key of a component.
fn component(name: &str) -> WiringKey {
    WiringKey::Component(name.to_owned())
}

/// The key of a path.
fn path(path: &str) -> WiringKey {
    WiringKey::Path(path.to_owned())
}

// Property: a message on `IsProviderFor` or on `DelegateComponent` is about that trait, and any
//   other message is about neither.
// Concern: a context, a key, or a namespace's key can have a name that starts like one of the two,
//   and an error taken for one on `IsProviderFor` is dropped.
// Handled: the trait that the message names is compared, by its whole name.
#[test]
fn the_message_tells_the_trait_of_a_conflict() {
    for (message, expected) in [
        (
            "conflicting implementations of trait `IsProviderFor<GreeterComponent, _>` for type \
             `App`",
            ConflictTrait::IsProviderFor,
        ),
        (
            "conflicting implementations of trait `IsProviderFor<GreeterComponent, _>` for type \
             `DelegateComponentTable`",
            ConflictTrait::IsProviderFor,
        ),
        (
            "conflicting implementations of trait `DelegateComponent<GreeterComponent>` for type \
             `App`",
            ConflictTrait::Delegate,
        ),
        (
            "conflicting implementations of trait `DelegateComponent<GreeterComponent>` for type \
             `IsProviderForApp`",
            ConflictTrait::Delegate,
        ),
        (
            "conflicting implementations of trait `DelegateComponent<IsProviderForKey>` for type \
             `App`",
            ConflictTrait::Delegate,
        ),
        (
            "conflicting implementations of trait `AppNamespace<_>` for type `GreeterComponent`",
            ConflictTrait::Other,
        ),
        (
            "conflicting implementations of trait `AppNamespace<_>` for type `DelegateComponentKey`",
            ConflictTrait::Other,
        ),
        (
            "conflicting implementations of trait `IsProviderForNamespace<_>` for type `Key`",
            ConflictTrait::Other,
        ),
        (
            "conflicting implementations of trait `cgp::prelude::IsProviderFor<Key, _>` for type \
             `App`",
            ConflictTrait::IsProviderFor,
        ),
    ] {
        assert_eq!(conflict_trait_of(message), expected, "{message}");
    }
}

// Property: a conflict of `IsProviderFor` impls is dropped exactly when an impl of that trait is at
//   the caret, and an impl of one other trait is both at the caret and at another label.
// Concern: dropping an error that no other error stands for would leave a failing build without
//   one.
// Handled: an `IsProviderFor` impl at each place is no such pair, and neither are impls of two
//   other traits.
#[test]
fn a_provider_marker_conflict_is_dropped_only_beside_its_twin() {
    for case in 0..32_u32 {
        let has = |bit: u32| case & (1 << bit) != 0;
        let mut cx = ConflictCx::default();
        for (bit, trait_did, range) in [
            (0, "IsProviderFor", LATER),
            (1, "Greeter", LATER),
            (2, "IsProviderFor", FIRST),
            (3, "Greeter", FIRST),
            (4, "DelegateComponent", FIRST),
        ] {
            if has(bit) {
                cx = cx.with_impl("an impl", trait_did, "App", range);
            }
        }
        let expected = (has(0) && has(1) && has(3)).then_some(Claim::Drop);
        assert_eq!(
            decide(&cx, ConflictTrait::IsProviderFor, &[LATER, FIRST]),
            expected,
            "case {case:05b}"
        );
    }
}

// Property: a label on the caret's own bytes is no other place.
// Concern: the caret's impls share every trait with themselves.
// Handled: the labels at the caret are left out before the impls are read.
#[test]
fn the_caret_alone_is_no_pair() {
    let cx = table((GREETER, "GreetHello"), (GREETER, "GreetBye")).with_impl(
        "Later twin",
        "IsProviderFor",
        "App",
        LATER,
    );
    for conflict_trait in [ConflictTrait::IsProviderFor, ConflictTrait::Delegate] {
        assert_eq!(decide(&cx, conflict_trait, &[LATER]), None);
        assert_eq!(decide(&cx, conflict_trait, &[]), None);
    }
}

// Property: a caret or a label on no entry leaves the error, also when an impl of another trait is
//   there.
#[test]
fn a_place_without_an_entry_leaves_the_error() {
    let wired = (GREETER, "GreetHello");
    for (first, later) in [(true, false), (false, true), (false, false)] {
        for conflict_trait in [ConflictTrait::Delegate, ConflictTrait::Other] {
            let mut cx = ConflictCx::default();
            for (is_entry, name, range) in [(first, "First", FIRST), (later, "Later", LATER)] {
                cx = match conflict_trait {
                    _ if !is_entry => cx.with_impl(name, "Greeter", "GreetHello", range),
                    ConflictTrait::Delegate => cx.with_entry(name, "App", wired, range),
                    _ => cx.with_registration(name, "AppNamespace", wired, range),
                };
            }
            assert_eq!(
                conflict(&cx, conflict_trait),
                None,
                "{conflict_trait:?}: an entry first: {first}, later: {later}"
            );
        }
    }
}

// Property: of several entries of wiring tables at one place that nothing tells apart, the first
//   that the wiring lists counts, and the conflict is reported on its table.
#[test]
fn the_first_listed_entry_at_a_place_counts() {
    let mut cx = table((GREETER, "GreetHello"), (GREETER, "GreetBye")).with_entry(
        "Other",
        "Shop",
        ("PricerComponent", "Fixed"),
        LATER,
    );
    let on = |context: &str| {
        Some(WiringConflict::DuplicateWiring(DuplicateWiring {
            context: context.to_owned(),
            key: component(GREETER),
        }))
    };
    assert_eq!(conflict(&cx, ConflictTrait::Delegate), on("App"));

    // The impls keep their order, so it is the list of the entries that decides.
    cx.entries.reverse();
    cx.entries[0].key = GREETER;
    assert_eq!(conflict(&cx, ConflictTrait::Delegate), on("Shop"));
}

/// A program with the entries of `Shop` and `App` at each of two places, of which only those of one
/// context overlap, each redirecting to a path of its own.
fn two_tables_at_each_place() -> ConflictCx {
    let mut cx = ConflictCx::default()
        .with_entry("Shop 1", "Shop", (GREETER, "@shop.one"), FIRST)
        .with_entry("App 1", "App", (GREETER, "@app.one"), FIRST)
        .with_entry("Shop 2", "Shop", (GREETER, "@shop.two"), LATER)
        .with_entry("App 2", "App", (GREETER, "@app.two"), LATER);
    cx.apart = vec![("Shop 1", "App 2"), ("App 1", "Shop 2")];
    cx
}

/// A redirect of the component that `context` has twice, to `first` and to `second`.
fn redirected(context: &str, first: &str, second: &str) -> Option<Claim<WiringConflict>> {
    Some(Claim::Take(WiringConflict::DuplicateRedirect(
        DuplicateRedirect {
            context: context.to_owned(),
            key: component(GREETER),
            first_path: first.to_owned(),
            second_path: second.to_owned(),
        },
    )))
}

// Property: of the entries at each place, the two that overlap are the pair, and of several such
//   pairs the one whose table the message names, in every order of the entries. A name that no
//   entry has leaves the first pair.
// Concern: a macro of the program writes the entries of several tables at one place, and a pair of
//   two tables would name a conflict that the program does not have.
// Handled: a pair whose impls overlap comes before any other.
#[test]
fn the_entries_that_overlap_and_are_named_are_the_pair() {
    let labels = [span(LATER), span(FIRST)];
    let decide = |cx: &ConflictCx, named| {
        cx.classify_wiring_conflict(ConflictTrait::Delegate, span(LATER), &labels, named)
    };
    let mut cx = two_tables_at_each_place();
    let app = redirected("App", "@app.one", "@app.two");
    let shop = redirected("Shop", "@shop.one", "@shop.two");
    for is_reversed in [false, true] {
        if is_reversed {
            cx.entries.reverse();
        }
        assert_eq!(decide(&cx, Some("App")), app);
        assert_eq!(decide(&cx, Some("Shop")), shop);
        for unknown in [None, Some("Park")] {
            let first = if is_reversed { &app } else { &shop };
            assert_eq!(decide(&cx, unknown), *first, "{unknown:?}");
        }
        // The overlap counts before the name.
        let mut only_app = cx.clone();
        only_app.apart.push(("Shop 1", "Shop 2"));
        assert_eq!(decide(&only_app, Some("Shop")), app);
    }
}

// Property: two entries at the caret are the pair when no other place is marked, and only when they
//   overlap. The error on their `IsProviderFor` impls is then dropped.
// Concern: a macro writes the entries of two contexts at one place too, which do not conflict, and
//   dropping an error beside them would leave a failing build without one.
// Handled: without two that overlap there is no pair, and the error is left.
#[test]
fn two_entries_at_one_place_are_a_pair_when_they_overlap() {
    let cx = ConflictCx::default()
        .with_entry("Shop 1", "Shop", (GREETER, "@shop.one"), LATER)
        .with_entry("App 1", "App", (GREETER, "@app.one"), LATER)
        .with_entry("App 2", "App", (GREETER, "@app.two"), LATER)
        .with_impl("Marker 1", "IsProviderFor", "App", LATER)
        .with_impl("Marker 2", "IsProviderFor", "App", LATER);
    let shop_apart = vec![("Shop 1", "App 1"), ("Shop 1", "App 2")];
    let mut pair = cx.clone();
    pair.apart = shop_apart.clone();
    let labels = [LATER, LATER];
    let expected = redirected("App", "@app.one", "@app.two");
    assert_eq!(decide(&pair, ConflictTrait::Delegate, &labels), expected);
    let dropped = decide(&pair, ConflictTrait::IsProviderFor, &labels);
    assert_eq!(dropped, Some(Claim::Drop));

    let mut none = cx;
    none.apart = shop_apart;
    none.apart.push(("App 1", "App 2"));
    for conflict_trait in [ConflictTrait::Delegate, ConflictTrait::IsProviderFor] {
        assert_eq!(decide(&none, conflict_trait, &labels), None);
    }
}

// Property: of several pairs that overlap, the one whose later impl comes from the macro call of
//   the caret is the pair, before one that the message names, in a table and in a namespace, and
//   whichever call comes first. Of two pairs of one call, the named one is.
// Concern: the calls of one macro write their impls at one place, and the message names one type
//   for the entries of one key in two namespaces, or of two keys in one table.
// Handled: the call of the later impl is compared before the name.
#[test]
fn the_pair_is_of_the_macro_call_of_the_caret() {
    let caret = |call| TestSpan {
        call,
        ..span(LATER)
    };
    for is_reversed in [false, true] {
        let names = if is_reversed {
            ["MallNamespace", "ShopNamespace"]
        } else {
            ["ShopNamespace", "MallNamespace"]
        };
        let mut table = ConflictCx::default();
        let mut namespace = ConflictCx::default();
        for (impl_did, name, path) in [
            ("first 1", names[0], "@one"),
            ("second 1", names[1], "@one"),
            ("first 2", names[0], "@two"),
            ("second 2", names[1], "@two"),
        ] {
            table = table.with_entry(impl_did, name, (GREETER, path), LATER);
            namespace = namespace.with_registration(impl_did, name, (GREETER, path), LATER);
        }
        for (mut cx, conflict_trait) in [
            (table, ConflictTrait::Delegate),
            (namespace, ConflictTrait::Other),
        ] {
            for first in ["first 1", "first 2"] {
                cx.apart.extend([(first, "second 1"), (first, "second 2")]);
            }
            cx.calls = vec![
                ("first 1", 1),
                ("second 1", 2),
                ("first 2", 3),
                ("second 2", 4),
            ];
            for named in [None, Some(GREETER), Some(names[0]), Some(names[1])] {
                for (call, name) in [(3, names[0]), (4, names[1])] {
                    let found =
                        cx.classify_wiring_conflict(conflict_trait, caret(call), &[], named);
                    assert_eq!(
                        found,
                        redirected(name, "@one", "@two"),
                        "call {call}, {named:?}"
                    );
                }
            }
            if conflict_trait == ConflictTrait::Delegate {
                cx.calls = vec![("first 2", 3), ("second 2", 3)];
                let found =
                    cx.classify_wiring_conflict(conflict_trait, caret(3), &[], Some(names[1]));
                assert_eq!(found, redirected(names[1], "@one", "@two"));
            }
        }
    }
}

// Property: an `IsProviderFor` error stays when the impls beside the two do not overlap, although
//   they are of one trait.
#[test]
fn twins_that_do_not_overlap_drop_nothing() {
    let mut cx = table((GREETER, "GreetHello"), (GREETER, "GreetBye")).with_impl(
        "Marker",
        "IsProviderFor",
        "App",
        LATER,
    );
    let labels = [LATER, FIRST];
    let found = decide(&cx, ConflictTrait::IsProviderFor, &labels);
    assert_eq!(found, Some(Claim::Drop));
    cx.apart = vec![("First", "Later")];
    assert_eq!(decide(&cx, ConflictTrait::IsProviderFor, &labels), None);
}

// Property: the entries of a namespace are chosen as those of a table are, by the key that the
//   message names where several pairs overlap.
#[test]
fn the_entries_of_a_namespace_are_chosen_alike() {
    let mut cx = ConflictCx::default()
        .with_registration("Shop 1", "ShopNamespace", (GREETER, "@one"), FIRST)
        .with_registration("Mall 1", "MallNamespace", (GREETER, "@one"), FIRST)
        .with_registration("Area 1", "MallNamespace", (AREA, "@one"), FIRST)
        .with_registration("Mall 2", "MallNamespace", (GREETER, "@two"), LATER)
        .with_registration("Area 2", "MallNamespace", (AREA, "@two"), LATER);
    cx.apart = vec![
        ("Shop 1", "Mall 2"),
        ("Shop 1", "Area 2"),
        ("Mall 1", "Area 2"),
        ("Area 1", "Mall 2"),
    ];
    for key in [GREETER, AREA] {
        let labels = [span(LATER), span(FIRST)];
        let found =
            cx.classify_wiring_conflict(ConflictTrait::Other, span(LATER), &labels, Some(key));
        let expected = WiringConflict::DuplicateRedirect(DuplicateRedirect {
            context: "MallNamespace".to_owned(),
            key: component(key),
            first_path: "@one".to_owned(),
            second_path: "@two".to_owned(),
        });
        assert_eq!(found, Some(Claim::Take(expected)), "`{key}`");
    }
}

// Property: of several labels, the first that is on an entry gives the earlier one.
#[test]
fn a_label_without_an_entry_is_passed() {
    let elsewhere = bytes(50, 60);
    for (cx, conflict_trait, context) in pairs((GREETER, "GreetHello"), (GREETER, "GreetBye")) {
        assert_eq!(
            decide(&cx, conflict_trait, &[elsewhere, LATER, FIRST]),
            Some(Claim::Take(WiringConflict::DuplicateWiring(
                DuplicateWiring {
                    context,
                    key: component(GREETER),
                }
            )))
        );
    }
}

// Property: two entries of a namespace at the caret are the pair, the first one the earlier, when
//   no label is on an entry elsewhere. One entry alone is no pair.
#[test]
fn two_entries_of_a_namespace_at_one_place_are_a_pair() {
    let one =
        ConflictCx::default().with_registration("First", "AppNamespace", (GREETER, "@one"), LATER);
    assert_eq!(decide(&one, ConflictTrait::Other, &[LATER]), None);
    // The impl between them is of no namespace, so it is no entry.
    let two = one
        .with_impl("Consumer", "CanGreet", "App", LATER)
        .with_registration("Later", "AppNamespace", (GREETER, "@two"), LATER);
    let expected = WiringConflict::DuplicateRedirect(DuplicateRedirect {
        context: "AppNamespace".to_owned(),
        key: component(GREETER),
        first_path: "@one".to_owned(),
        second_path: "@two".to_owned(),
    });
    assert_eq!(
        decide(&two, ConflictTrait::Other, &[LATER]),
        Some(Claim::Take(expected))
    );
}

// Property: for one key, two redirects are a duplicate redirect with both paths in the order of the
//   entries, one redirect collides with the other entry's provider in either order, and two
//   providers are a key wired twice.
#[test]
fn what_the_entries_map_one_key_to_decides_the_conflict() {
    for (cx, conflict_trait, context) in pairs((GREETER, "@one"), (GREETER, "@two")) {
        assert_eq!(
            conflict(&cx, conflict_trait),
            Some(WiringConflict::DuplicateRedirect(DuplicateRedirect {
                context,
                key: component(GREETER),
                first_path: "@one".to_owned(),
                second_path: "@two".to_owned(),
            }))
        );
    }
    for (first, later) in [("@one", "GreetHello"), ("GreetHello", "@one")] {
        for (cx, conflict_trait, context) in pairs((GREETER, first), (GREETER, later)) {
            assert_eq!(
                conflict(&cx, conflict_trait),
                Some(WiringConflict::RedirectCollision(RedirectCollision {
                    context,
                    key: component(GREETER),
                    path: "@one".to_owned(),
                    provider: Some("GreetHello".to_owned()),
                    params: Vec::new(),
                })),
                "{first} before {later}"
            );
        }
    }
    for (cx, conflict_trait, context) in pairs((GREETER, "GreetHello"), (GREETER, "GreetBye")) {
        assert_eq!(
            conflict(&cx, conflict_trait),
            Some(WiringConflict::DuplicateWiring(DuplicateWiring {
                context,
                key: component(GREETER),
            }))
        );
    }
}

// Property: an entry for every key counts by what it maps the other entry's key to, and the
//   conflict names that key, whichever of the two comes first.
// Concern: such an entry's own type is a parameter, which says nothing of the key.
// Handled: the test gives it a redirect there, which no expected conflict names.
#[test]
fn an_entry_for_every_key_counts_at_the_other_key() {
    let every = (EVERY_KEY, "@never");
    let one = (AREA, "RectangleArea");
    for (first, later, join) in [(every, one, "First"), (one, every, "Later")] {
        for (mut cx, conflict_trait, context) in pairs(first, later) {
            cx.bounds = vec![(join, "BaseNs")];
            cx.joined = vec![(join, AREA, "@app.area")];
            assert_eq!(
                conflict(&cx, conflict_trait),
                Some(WiringConflict::RedirectCollision(RedirectCollision {
                    context,
                    key: component(AREA),
                    path: "@app.area".to_owned(),
                    provider: Some("RectangleArea".to_owned()),
                    params: vec!["Shape".to_owned()],
                })),
                "the join is {join}"
            );
        }
    }
}

// Property: a provider is named only when the program names it: a type that holds a parameter of
//   the impl is not, and neither is an entry without a type for the key.
#[test]
fn a_provider_that_the_program_does_not_name_is_left_out() {
    let provider = |cx: &ConflictCx, conflict_trait| match conflict(cx, conflict_trait) {
        Some(WiringConflict::RedirectCollision(collision)) => collision.provider,
        other => panic!("a redirect collides, not {other:?}"),
    };
    for (cx, conflict_trait, _) in pairs((GREETER, "@one"), (GREETER, "Any<T>")) {
        assert_eq!(provider(&cx, conflict_trait), None, "a parameter");
    }
    for (mut cx, conflict_trait, _) in pairs((GREETER, "@one"), (GREETER, "GreetHello")) {
        cx.delegates.retain(|(entry, _)| *entry != "Later");
        assert_eq!(provider(&cx, conflict_trait), None, "no type");
    }
    for (mut cx, conflict_trait, _) in pairs((EVERY_KEY, "T"), (GREETER, "@one")) {
        cx.bounds = vec![("First", "BaseNs")];
        assert_eq!(provider(&cx, conflict_trait), None, "no entry at the key");
    }
}

// Property: two entries for every key are two joins in a wiring table, also of one namespace. In a
//   namespace they are entries like any other: one key twice, or two that overlap.
#[test]
fn two_entries_for_every_key_are_two_joins_of_a_table() {
    let every = (EVERY_KEY, "T");
    for second in ["BaseNs", "OtherNs"] {
        let bounds = vec![("First", "BaseNs"), ("Later", second)];
        let mut cx = table(every, every);
        cx.bounds = bounds.clone();
        assert_eq!(
            conflict(&cx, ConflictTrait::Delegate),
            Some(WiringConflict::MultipleNamespaces(MultipleNamespaces {
                context: "App".to_owned(),
                first: "BaseNs".to_owned(),
                second: second.to_owned(),
            }))
        );

        let mut cx = namespace(every, every);
        cx.bounds = bounds;
        cx.covering = vec![("Later", "First")];
        let context = "AppNamespace".to_owned();
        let blanket = |name: &str| WiringKey::Blanket(name.to_owned());
        let expected = if second == "BaseNs" {
            WiringConflict::DuplicateWiring(DuplicateWiring {
                context,
                key: blanket("BaseNs"),
            })
        } else {
            WiringConflict::OverlappingWiring(OverlappingWiring {
                context,
                conflicting: blanket("BaseNs"),
                first: blanket("OtherNs"),
            })
        };
        assert_eq!(conflict(&cx, ConflictTrait::Other), Some(expected));
    }
}

// Property: an entry for every key whose impl bounds the key by no trait maps nothing. So a
//   redirect beside it collides without a provider, and a provider beside it leaves the error.
// Concern: the key of such an entry has no wording, and the later entry of a namespace is asked for
//   one before the two are related.
// Handled: rustc labels such an impl as the earlier one in the fixture
//   `hand_written_entry_for_every_key`. As the later one, it is a conflict in a table alone.
#[test]
fn an_entry_for_every_key_without_a_bound_gives_no_provider() {
    let every = (EVERY_KEY, "GreetHello");
    let redirect = (GREETER, "@one");
    let collision = |context: &str| {
        Some(WiringConflict::RedirectCollision(RedirectCollision {
            context: context.to_owned(),
            key: component(GREETER),
            path: "@one".to_owned(),
            provider: None,
            params: Vec::new(),
        }))
    };
    for (cx, conflict_trait, context) in pairs(every, redirect) {
        assert_eq!(conflict(&cx, conflict_trait), collision(&context));
    }
    let later = |cx, conflict_trait| conflict(&cx, conflict_trait);
    let in_table = later(table(redirect, every), ConflictTrait::Delegate);
    assert_eq!(in_table, collision("App"));
    let in_namespace = later(namespace(redirect, every), ConflictTrait::Other);
    assert_eq!(in_namespace, None);
    for (cx, conflict_trait, _) in pairs(every, (GREETER, "GreetBye")) {
        assert_eq!(conflict(&cx, conflict_trait), None);
    }
}

// Property: of two different keys, the one that covers the other is said to: the later entry's
//   when it does, and else the earlier one's, over the key that the two share. That they redirect
//   changes nothing.
#[test]
fn the_covering_key_is_the_one_that_covers() {
    let (wide, narrow) = ("@app.Item", "@app.String");
    for delegate in ["GreetHello", "@elsewhere"] {
        for (mut cx, conflict_trait, context) in pairs((narrow, delegate), (wide, delegate)) {
            cx.covering = vec![("Later", "First")];
            assert_eq!(
                conflict(&cx, conflict_trait),
                Some(WiringConflict::OverlappingWiring(OverlappingWiring {
                    context,
                    conflicting: path(narrow),
                    first: path(wide),
                })),
                "the later key covers"
            );
        }
        for (mut cx, conflict_trait, context) in pairs((wide, delegate), (narrow, delegate)) {
            cx.shared = vec![("First", "Later", "@app.String.u8")];
            assert_eq!(
                conflict(&cx, conflict_trait),
                Some(WiringConflict::OverlappingWiring(OverlappingWiring {
                    context,
                    conflicting: path("@app.String.u8"),
                    first: path(wide),
                })),
                "the later key does not cover"
            );
        }
    }
}

// Property: a conflict that would name a key without a wording is left: either entry's, also of two
//   that redirect, and the one that two entries share.
#[test]
fn a_key_without_a_wording_leaves_the_error() {
    let unworded = |delegate| (UNWORDED_KEY, delegate);
    let plain = (GREETER, "GreetHello");
    for (first, later) in [
        (unworded("GreetHello"), plain),
        (plain, unworded("GreetHello")),
        (unworded("GreetHello"), unworded("GreetBye")),
        (unworded("@one"), unworded("@two")),
        (unworded("@one"), unworded("GreetBye")),
    ] {
        for (mut cx, conflict_trait, _) in pairs(first, later) {
            cx.covering = vec![("Later", "First"), ("First", "Later")];
            assert_eq!(
                conflict(&cx, conflict_trait),
                None,
                "{first:?} before {later:?}, {conflict_trait:?}"
            );
        }
    }
    for shared in [None, Some(UNWORDED_KEY)] {
        for (mut cx, conflict_trait, _) in pairs(("@app.Item", "One"), ("@app.String", "Two")) {
            let shared = shared.map(|key| ("First", "Later", key));
            cx.shared = shared.into_iter().collect();
            assert_eq!(conflict(&cx, conflict_trait), None, "sharing {shared:?}");
        }
    }
}
