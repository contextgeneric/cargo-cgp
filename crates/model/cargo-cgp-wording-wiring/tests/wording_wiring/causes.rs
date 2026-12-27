//! The `Causes` set over the shipped leaf: what the merge does with the `help` facts of a real
//! cause, and how a lead relies on one cause per distinct leaf. The tests of `cargo-cgp-cause` hold
//! the invariant itself, over a leaf of their own.

use cargo_cgp_cause::{CanMergeCauses as _, DepNode, Subject};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_leaf::{Leaf, coalesce_underived_fields};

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
