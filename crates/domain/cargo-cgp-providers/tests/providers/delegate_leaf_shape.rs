//! The shape of an unmet `DelegateComponent` leaf, decided over a stand-in for the compiler's
//! facts.
//!
//! The specification is the case list on `delegate_leaf_shape`. The domain is a key of three kinds,
//! an obligation above on two types and of two traits or none, three booleans, and an optional
//! finding, so each property is checked over every combination its precondition admits.

use std::cell::Cell;

use cargo_cgp_facts::{
    BoundParts, CanFindOwnerImpl, CanReadBoundParts, CanReadComponentKey, CanSplitPath,
    HasDefIdType, HasTraitRefType, HasTyType,
};
use cargo_cgp_providers::{
    CanDecideDelegateLeaf as _, CanFindOtherArguments, CanMatchKey, DelegateLeafShape,
    ProviderForOtherArguments, UnmetLookup,
};

/// The types and the definitions that every lookup of the tests is about.
const CONTEXT: &str = "App";
const OWNER: &str = "GreetPerson";
const OTHER_TYPE: &str = "Greet";
const LOOKUP_TRAIT: &str = "DelegateComponent";
const PROVIDER_TRAIT: &str = "Greeter";
const PLAIN_TRAIT: &str = "HoldsNumbers";
const COMPONENT: &str = "GreeterComponent";
const OTHER_KEY: &str = "NamerComponent";
const PATH: &str = "@app.GreeterComponent";

/// The obligation above a lookup: a trait and the type that it is asked of.
type Above = (&'static str, &'static str);

/// A stand-in for the compiler: each fact is a field, and the solver-backed finder counts its
/// reads.
#[derive(Debug)]
struct Facts {
    on_context: bool,
    key: &'static str,
    above: Option<Above>,
    owner_has_own_impl: bool,
    owner_wires_other_key: bool,
    other_arguments: Option<ProviderForOtherArguments>,
    other_arguments_reads: Cell<usize>,
}

impl Facts {
    /// Whether the lookup is off the context, with an obligation above it.
    fn is_below_another_type(&self) -> bool {
        !self.on_context && self.above.is_some()
    }

    /// Whether the obligation above asks the owner for the component that the lookup looks up.
    fn asks_for_the_component(&self) -> bool {
        self.above == Some((PROVIDER_TRAIT, OWNER)) && self.key == COMPONENT
    }
}

impl HasTyType for Facts {
    type Ty = &'static str;
}

impl HasDefIdType for Facts {
    type DefId = &'static str;
}

impl HasTraitRefType for Facts {
    type TraitRef = Above;
}

impl CanSplitPath for Facts {
    fn split_path(&self, ty: &'static str) -> Option<(&'static str, &'static str)> {
        assert_eq!(ty, self.key, "the key alone may be a path");
        (ty == PATH).then_some(("Greeter", "Nil"))
    }
}

impl CanReadBoundParts for Facts {
    fn bound_parts(&self, (trait_did, owner): Above) -> BoundParts<Self> {
        BoundParts::<Self> { trait_did, owner }
    }
}

impl CanReadComponentKey for Facts {
    fn component_key_of(&self, trait_did: &'static str) -> Option<&'static str> {
        (trait_did == PROVIDER_TRAIT).then_some(COMPONENT)
    }
}

impl CanMatchKey for Facts {
    fn key_covers(&self, key: &'static str, component: &'static str) -> bool {
        assert_eq!(key, COMPONENT, "the component's key covers the lookup's");
        key == component
    }
}

impl CanFindOtherArguments for Facts {
    fn provider_for_other_arguments(&self, parent: Above) -> Option<ProviderForOtherArguments> {
        assert_eq!(Some(parent), self.above);
        self.other_arguments_reads
            .set(self.other_arguments_reads.get() + 1);
        self.other_arguments.clone()
    }
}

impl CanFindOwnerImpl for Facts {
    fn owner_has_impl_of(&self, trait_did: &'static str, owner: &'static str) -> bool {
        assert_eq!(owner, OWNER);
        match trait_did {
            LOOKUP_TRAIT => self.owner_wires_other_key,
            PROVIDER_TRAIT => self.owner_has_own_impl,
            _ => panic!("no decision needs an impl of `{trait_did}`"),
        }
    }
}

/// The shape of the lookup that `facts` describe.
fn delegate_leaf_shape(facts: &Facts) -> Option<DelegateLeafShape> {
    facts.delegate_leaf_shape(&UnmetLookup::<Facts> {
        lookup_trait: LOOKUP_TRAIT,
        owner: if facts.on_context { CONTEXT } else { OWNER },
        key: facts.key,
        context: CONTEXT,
        parent: facts.above,
    })
}

/// A cause the other-arguments finder could return; the decision passes it through unread.
fn other_arguments_cause() -> ProviderForOtherArguments {
    ProviderForOtherArguments {
        provider: "GreetPerson".to_owned(),
        provider_trait: "Greeter".to_owned(),
        param: None,
        provided: vec!["Person".to_owned()],
        required: "App".to_owned(),
    }
}

/// Every combination of the facts, with a found and an absent other-arguments cause.
fn all_facts() -> Vec<Facts> {
    let mut all = Vec::new();
    let above = [
        None,
        Some((PROVIDER_TRAIT, OWNER)),
        Some((PROVIDER_TRAIT, OTHER_TYPE)),
        Some((PLAIN_TRAIT, OWNER)),
        Some((PLAIN_TRAIT, OTHER_TYPE)),
    ];
    for key in [COMPONENT, OTHER_KEY, PATH] {
        for above in above {
            for bits in 0u8..16 {
                all.push(Facts {
                    on_context: bits & 1 != 0,
                    key,
                    above,
                    owner_has_own_impl: bits & 2 != 0,
                    owner_wires_other_key: bits & 4 != 0,
                    other_arguments: (bits & 8 != 0).then(other_arguments_cause),
                    other_arguments_reads: Cell::new(0),
                });
            }
        }
    }
    all
}

/// Check that every combination that `admits` takes has the shape that `expected` gives.
fn check_shapes(
    admits: impl Fn(&Facts) -> bool,
    expected: impl Fn(&Facts) -> Option<DelegateLeafShape>,
) {
    let admitted: Vec<_> = all_facts().into_iter().filter(admits).collect();
    assert!(!admitted.is_empty(), "the property is about some facts");
    for facts in admitted {
        assert_eq!(delegate_leaf_shape(&facts), expected(&facts), "{facts:?}");
    }
}

// Property: for all facts with `on_context`, the shape is `RedirectWiring` when the key is a path
// and `Wiring` otherwise, whatever the other facts say.
#[test]
fn on_the_context_the_key_alone_decides() {
    check_shapes(
        |facts| facts.on_context,
        |facts| {
            Some(if facts.key == PATH {
                DelegateLeafShape::RedirectWiring
            } else {
                DelegateLeafShape::Wiring
            })
        },
    );
}

// Property: for all facts off the context with no parent, the leaf is a dead-end (`None`).
#[test]
fn off_the_context_without_a_parent_is_a_dead_end() {
    check_shapes(|facts| !facts.on_context && facts.above.is_none(), |_| None);
}

// Property: for all facts off the context, under a parent that is on another type, that is of no
// provider trait, or whose component has another key, the shape is `DispatchEntry`, whatever the
// owner implements and wires.
#[test]
fn a_lookup_that_no_provider_trait_makes_is_a_missing_entry() {
    check_shapes(
        |facts| facts.is_below_another_type() && !facts.asks_for_the_component(),
        |_| Some(DelegateLeafShape::DispatchEntry),
    );
}

// Property: for all facts off the context, where a provider trait looks its component up on a type
// with an impl of its own, the shape is the other-arguments cause, or `None` without one, whatever
// the type wires.
#[test]
fn a_provider_with_an_impl_names_the_other_arguments() {
    check_shapes(
        |facts| {
            facts.is_below_another_type()
                && facts.asks_for_the_component()
                && facts.owner_has_own_impl
        },
        |facts| {
            facts
                .other_arguments
                .clone()
                .map(DelegateLeafShape::OtherArguments)
        },
    );
}

// Property: for all facts off the context, where a provider trait looks its component up on a type
// without an impl of its own, the shape is `DispatchEntry` when the type wires another key, and
// `NotAProvider` otherwise.
#[test]
fn a_wired_type_without_an_impl_is_an_aggregate_or_no_provider() {
    check_shapes(
        |facts| {
            facts.is_below_another_type()
                && facts.asks_for_the_component()
                && !facts.owner_has_own_impl
        },
        |facts| {
            Some(if facts.owner_wires_other_key {
                DelegateLeafShape::DispatchEntry
            } else {
                DelegateLeafShape::NotAProvider
            })
        },
    );
}

// Concern: the other-arguments finder runs a query of the compiler's solver, so it must be read at
// most once, and only for a provider with an impl of its own that its trait looks up.
// Handled: the decision reads it in that branch alone.
#[test]
fn the_solver_backed_finder_runs_only_for_a_provider_with_an_impl() {
    for facts in all_facts() {
        delegate_leaf_shape(&facts);
        let reached = facts.is_below_another_type()
            && facts.asks_for_the_component()
            && facts.owner_has_own_impl;
        assert_eq!(facts.other_arguments_reads.get(), usize::from(reached));
    }
}
