//! The shape of an unmet `DelegateComponent` leaf, decided over a stand-in for the compiler's
//! facts.
//!
//! The specification is the case list on `delegate_leaf_shape`. The domain is six booleans and an
//! optional finding, so each property is checked over every combination its precondition admits.

use std::cell::Cell;

use cargo_cgp_facts::{
    BoundParts, CanFindOwnerImpl, CanReadBoundParts, CanSplitPath, HasDefIdType, HasTraitRefType,
    HasTyType,
};
use cargo_cgp_providers::{
    CanDecideDelegateLeaf as _, CanFindOtherArguments, CanRecognizeBlanketDeadEnd,
    DelegateLeafShape, ProviderForOtherArguments, UnmetLookup,
};

/// The types, the definition, and the obligation that every lookup of the tests is about.
const CONTEXT: &str = "App";
const OWNER: &str = "GreetPerson";
const KEY: &str = "GreeterComponent";
const LOOKUP_TRAIT: &str = "DelegateComponent";
const PARENT: &str = "GreetPerson: Greeter<App>";
const PARENT_ON_ANOTHER_TYPE: &str = "Greet: Greeter<App>";

/// A stand-in for the compiler: each fact is a field, and the solver-backed finder counts its
/// reads.
struct Facts {
    on_context: bool,
    key_is_path: bool,
    has_parent: bool,
    blanket_dead_end: bool,
    other_arguments: Option<ProviderForOtherArguments>,
    parent_on_another_type: bool,
    owner_wires_other_key: bool,
    other_arguments_reads: Cell<usize>,
}

impl Facts {
    /// The obligation above the lookup, which is on the owner or on another type.
    fn parent(&self) -> &'static str {
        if self.parent_on_another_type {
            PARENT_ON_ANOTHER_TYPE
        } else {
            PARENT
        }
    }
}

impl HasTyType for Facts {
    type Ty = &'static str;
}

impl HasDefIdType for Facts {
    type DefId = &'static str;
}

impl HasTraitRefType for Facts {
    type TraitRef = &'static str;
}

impl CanSplitPath for Facts {
    fn split_path(&self, ty: &'static str) -> Option<(&'static str, &'static str)> {
        assert_eq!(ty, KEY, "the key alone may be a path");
        self.key_is_path.then_some(("Greeter", "Nil"))
    }
}

impl CanRecognizeBlanketDeadEnd for Facts {
    fn is_blanket_dead_end(&self, owner: &'static str, parent: &'static str) -> bool {
        assert_eq!((owner, parent), (OWNER, self.parent()));
        self.blanket_dead_end
    }
}

impl CanFindOtherArguments for Facts {
    fn provider_for_other_arguments(
        &self,
        parent: &'static str,
    ) -> Option<ProviderForOtherArguments> {
        assert_eq!(parent, self.parent());
        self.other_arguments_reads
            .set(self.other_arguments_reads.get() + 1);
        self.other_arguments.clone()
    }
}

impl CanReadBoundParts for Facts {
    fn bound_parts(&self, bound: &'static str) -> BoundParts<Self> {
        assert_eq!(bound, self.parent(), "the parent alone is read");
        BoundParts::<Self> {
            trait_did: "Greeter",
            owner: bound.split(':').next().expect("a bound has a type"),
        }
    }
}

impl CanFindOwnerImpl for Facts {
    fn owner_has_impl_of(&self, trait_did: &'static str, owner: &'static str) -> bool {
        assert_eq!((trait_did, owner), (LOOKUP_TRAIT, OWNER));
        self.owner_wires_other_key
    }
}

/// The shape of the lookup that `facts` describe.
fn delegate_leaf_shape(facts: &Facts) -> Option<DelegateLeafShape> {
    facts.delegate_leaf_shape(&UnmetLookup::<Facts> {
        lookup_trait: LOOKUP_TRAIT,
        owner: if facts.on_context { CONTEXT } else { OWNER },
        key: KEY,
        context: CONTEXT,
        parent: facts.has_parent.then_some(facts.parent()),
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

/// Every combination of the six booleans and of a found or absent other-arguments cause.
fn all_facts() -> impl Iterator<Item = Facts> {
    (0u8..64).flat_map(|bits| {
        [None, Some(other_arguments_cause())].map(move |other_arguments| Facts {
            on_context: bits & 1 != 0,
            key_is_path: bits & 2 != 0,
            has_parent: bits & 4 != 0,
            blanket_dead_end: bits & 8 != 0,
            other_arguments,
            parent_on_another_type: bits & 16 != 0,
            owner_wires_other_key: bits & 32 != 0,
            other_arguments_reads: Cell::new(0),
        })
    })
}

// Property: for all facts with `on_context`, the shape is `RedirectWiring` when the key is a path
// and `Wiring` otherwise, whatever the other facts say.
#[test]
fn on_the_context_the_key_alone_decides() {
    for facts in all_facts().filter(|facts| facts.on_context) {
        let expected = if facts.key_is_path {
            DelegateLeafShape::RedirectWiring
        } else {
            DelegateLeafShape::Wiring
        };
        assert_eq!(delegate_leaf_shape(&facts), Some(expected));
    }
}

// Property: for all facts off the context with no parent, the leaf is a dead-end (`None`).
#[test]
fn off_the_context_without_a_parent_is_a_dead_end() {
    for facts in all_facts().filter(|facts| !facts.on_context && !facts.has_parent) {
        assert_eq!(delegate_leaf_shape(&facts), None);
    }
}

// Property: for all facts off the context, under a parent, on a blanket dead-end, the shape is
// `None` when no other arguments explain the mismatch, a `DispatchEntry` for a path key, and the
// other-arguments cause otherwise, whatever the table facts say.
#[test]
fn a_blanket_dead_end_names_the_other_arguments() {
    for facts in
        all_facts().filter(|facts| !facts.on_context && facts.has_parent && facts.blanket_dead_end)
    {
        let expected = facts.other_arguments.clone().map(|other_arguments| {
            if facts.key_is_path {
                DelegateLeafShape::DispatchEntry
            } else {
                DelegateLeafShape::OtherArguments(other_arguments)
            }
        });
        assert_eq!(delegate_leaf_shape(&facts), expected);
    }
}

// Property: for all facts off the context, under a parent, and not on a blanket dead-end, the shape
// is `DispatchEntry` when the owner is a table (a path key, a parent on another type, or an owner
// wiring another key) and `NotAProvider` otherwise.
#[test]
fn a_table_misses_an_entry_and_a_wired_type_is_not_a_provider() {
    for facts in
        all_facts().filter(|facts| !facts.on_context && facts.has_parent && !facts.blanket_dead_end)
    {
        let expected =
            if facts.key_is_path || facts.parent_on_another_type || facts.owner_wires_other_key {
                DelegateLeafShape::DispatchEntry
            } else {
                DelegateLeafShape::NotAProvider
            };
        assert_eq!(delegate_leaf_shape(&facts), Some(expected));
    }
}

// Concern: the other-arguments finder runs a query of the compiler's solver, so it must be read at
// most once, and only on a blanket dead-end under a parent off the context.
// Handled: the decision reads it in that branch alone.
#[test]
fn the_solver_backed_finder_runs_only_on_a_blanket_dead_end() {
    for facts in all_facts() {
        delegate_leaf_shape(&facts);
        let reached = !facts.on_context && facts.has_parent && facts.blanket_dead_end;
        assert_eq!(facts.other_arguments_reads.get(), usize::from(reached));
    }
}
