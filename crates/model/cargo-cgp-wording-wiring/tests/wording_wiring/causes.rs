//! The `Causes` set over the shipped leaf: what the merge does with the `help` facts of a real
//! cause, and how a lead relies on one cause per distinct leaf. The tests of `cargo-cgp-cause` hold
//! the invariant itself, over a leaf of their own.

use cargo_cgp_bounds::AbstractTypeBound;
use cargo_cgp_cause::{CanMergeCauses as _, DepNode, Subject};
use cargo_cgp_fields::{CopiedFieldFix, CopiedFieldNotCopy, Field, FieldFix, FieldIssue, ReadAs};
use cargo_cgp_leaf::{Leaf, coalesce_underived_fields, without_explained_reads};

use super::support::{
    Cause, ChainNode, LeafCx, causes_of, describe_cause, field_leaf, fix_help_messages, identity,
};

/// A cause reaching `owner`'s `name` field through the named consumer: the shape one member of a
/// coalesced block contributes, each member reaching the shared cause down its own chain.
fn field_cause_via(consumer: &str, name: &str, owner: &str, issue: FieldIssue) -> Cause {
    let leaf = field_leaf(name, owner, issue);
    Cause {
        paths: vec![vec![
            ChainNode::Hop(DepNode::Consumer {
                trait_ref: consumer.to_owned(),
                subject: Subject::Type(owner.to_owned()),
                is_context: true,
            }),
            ChainNode::Leaf(leaf.clone()),
        ]],
        leaf,
    }
}

/// The hop an anchor heads a recovered chain with: the wrapper trait the programmer wrote.
fn wrapper_hop() -> DepNode {
    DepNode::Trait {
        trait_ref: "CanGreetChecked".to_owned(),
        subject: Subject::Type("App".to_owned()),
    }
}

// Property: for all sets of underived fields on one struct, the cause they coalesce into has one
//   lead naming every field and one derive `help` (the error-code catalog's `CGP-E111`).
#[test]
fn two_underived_fields_read_as_one_lead_and_one_help() {
    let coalesced = coalesce_underived_fields(&[
        field_cause_via("CanDescribe", "height", "Rectangle", FieldIssue::Present),
        field_cause_via("CanDescribe", "width", "Rectangle", FieldIssue::Present),
    ]);
    // One lead, listing both fields; one derive help, naming the one fix.
    assert_eq!(
        describe_cause(&coalesced[0].leaf),
        "`HasField` not derived for fields `height` and `width` of `Rectangle`"
    );
    assert_eq!(
        fix_help_messages(&coalesced),
        vec!["add `#[derive(HasField)]` to `Rectangle`".to_owned()]
    );
}

/// The invariant exists for this: a duplicate-leaf list makes a downstream reader count one mistake
/// several times, most visibly as a lead naming one underived field once per consumer that reads
/// it. The type makes that unreachable: no constructor produces the bad list.
// Property: for all collections of causes naming one underived field, the coalesced lead names that
//   field once (`Causes`'s invariant, as the lead relies on it).
#[test]
fn one_underived_field_never_reads_as_three() {
    let causes = causes_of([
        field_cause_via("CanFoo", "name", "App", FieldIssue::Present),
        field_cause_via("CanBar", "name", "App", FieldIssue::Present),
        field_cause_via("CanBaz", "name", "App", FieldIssue::Present),
    ]);

    let coalesced = coalesce_underived_fields(&causes);
    assert_eq!(
        describe_cause(&coalesced[0].leaf),
        "`HasField` not derived for field `name` of `App`"
    );
}

// Property: for all sub-chains that reach one leaf through equal hops, whatever facts for a `help`
//   each one carries, the cause has one path. Its end is the leaf's identity, and the cause's own
//   leaf keeps the facts on which the routes agree (`add_cause`'s doc).
#[test]
fn routes_that_differ_in_help_facts_alone_are_one_path() {
    let requiring = |ty: &str| {
        Leaf::Field(Field {
            name: "height".to_owned(),
            owner: "App".to_owned(),
            issue: FieldIssue::Missing,
            fix: FieldFix {
                confirmed: true,
                ty: Some(cargo_cgp_fields::FieldTyText::Writable(ty.to_owned())),
                ..FieldFix::default()
            },
        })
    };
    let sub_chain = |leaf: Leaf| {
        let end = ChainNode::Leaf(leaf.clone());
        (leaf, vec![ChainNode::Hop(wrapper_hop()), end])
    };

    let causes = LeafCx.from_sub_chains([sub_chain(requiring("f64")), sub_chain(requiring("u32"))]);

    let agreed = field_leaf("height", "App", FieldIssue::Missing);
    let end = ChainNode::Leaf(identity(&agreed));
    let expected = Cause {
        leaf: agreed,
        paths: vec![vec![ChainNode::Hop(wrapper_hop()), end]],
    };
    assert_eq!(causes.to_vec(), [expected]);
}

/// A cause of the property below: a field that `App` reads by value, as the abstract type of a
/// trait and a context or as a plain type, a bound that such a type misses, or a missing field.
/// Each trait but that of `Unit` calls its type `Scalar`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Given {
    Read(Option<(&'static str, &'static str)>),
    Bound(&'static str, &'static str, &'static str),
    Missing,
}

impl Given {
    fn leaf(self) -> Leaf {
        let owned = |text: &str| text.to_owned();
        let type_of = |trait_name: &str| match trait_name {
            "HasUnitType" => owned("Unit"),
            _ => owned("Scalar"),
        };
        match self {
            Given::Read(read) => Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
                field: format!("read as {read:?}"),
                owner: owned("App"),
                field_ty: owned("String"),
                fix: CopiedFieldFix {
                    read_as: read.map(|(trait_name, context)| ReadAs {
                        name: type_of(trait_name),
                        trait_name: owned(trait_name),
                        context: owned(context),
                    }),
                    ..CopiedFieldFix::default()
                },
            }),
            Given::Bound(trait_name, context, required) => {
                Leaf::AbstractTypeBound(AbstractTypeBound {
                    name: type_of(trait_name),
                    trait_name: owned(trait_name),
                    context: owned(context),
                    ty: owned("String"),
                    required: owned(required),
                    is_own_key: false,
                })
            }
            Given::Missing => field_leaf("name", "App", FieldIssue::Missing),
        }
    }
}

// Property: for all lists of up to three causes, `without_explained_reads` gives the list without
//   the reads as an abstract type that a cause of the list says has to be `Copy`, in the same
//   order. A read stays beside another bound of the type, another type, the type of another
//   context, and one of the same name from another trait or from the same trait with an argument.
//   So does a read as a plain type.
#[test]
fn a_read_goes_exactly_where_the_bound_of_its_type_explains_it() {
    let all = [
        Given::Read(Some(("HasScalarType", "App"))),
        Given::Read(Some(("HasScalarType", "Other"))),
        Given::Read(Some(("HasScalarType<u8>", "App"))),
        Given::Read(Some(("HasPriceType", "App"))),
        Given::Read(Some(("HasUnitType", "App"))),
        Given::Read(None),
        Given::Bound("HasScalarType", "App", "Copy"),
        Given::Bound("HasScalarType", "App", "Debug"),
        Given::Bound("HasUnitType", "App", "Copy"),
        Given::Missing,
    ];
    let check = |given: &[Given]| {
        let causes = causes_of(given.iter().map(|given| Cause {
            leaf: given.leaf(),
            paths: vec![vec![ChainNode::Leaf(given.leaf())]],
        }));
        let is_explained = |read: &Given| match *read {
            Given::Read(Some((trait_name, context))) => {
                given.contains(&Given::Bound(trait_name, context, "Copy"))
            }
            _ => false,
        };
        let kept: Vec<Leaf> = given
            .iter()
            .filter(|read| !is_explained(read))
            .map(|given| given.leaf())
            .collect();
        let found = without_explained_reads(&causes);
        let found: Vec<Leaf> = found.iter().map(|cause| cause.leaf.clone()).collect();
        assert_eq!(found, kept, "{given:?}");
    };
    check(&[]);
    for first in all {
        check(&[first]);
        for second in all.into_iter().filter(|&other| other != first) {
            check(&[first, second]);
            for third in all
                .into_iter()
                .filter(|other| ![first, second].contains(other))
            {
                check(&[first, second, third]);
            }
        }
    }
}
