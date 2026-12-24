//! The `Causes` set over the shipped leaf: what the merge does with the `help` facts of a real
//! cause and with a type that is no provider, and how a lead relies on one cause per distinct leaf.
//! The tests of `cargo-cgp-cause` hold the invariant itself, over a leaf of their own.

use cargo_cgp_cause::{CanMergeCauses as _, DepNode, RenderNode as _, Subject};
use cargo_cgp_error_processing::{
    Field, FieldFix, FieldIssue, Leaf, NotAProvider, NotAProviderFix, coalesce_underived_fields,
};
use cargo_cgp_partial::{PartialKind, PartialValue};

use super::support::{Cause, ChainNode, LeafCx, causes_of, describe_cause, field_leaf, identity};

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
                ty: Some(ty.to_owned()),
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

fn provider_hop(provider: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Provider {
        trait_ref: "Greeter".to_owned(),
        subject: Subject::Type("App".to_owned()),
        provider: provider.to_owned(),
    })
}

fn not_a_provider(provider: &str) -> Leaf {
    Leaf::NotAProvider(NotAProvider {
        provider: provider.to_owned(),
        provider_trait: "Greeter".to_owned(),
        fix: NotAProviderFix::default(),
    })
}

// Property: a provider hop directly above a not-a-provider leaf for the same provider renders as
//   the requirement template of `CGP-E102` in the error-code catalog.
#[test]
fn the_hop_above_a_not_a_provider_leaf_reads_as_a_requirement() {
    let leaf = not_a_provider("NotAGreeter");
    let causes = LeafCx.from_sub_chains([(
        leaf.clone(),
        vec![
            provider_hop("WrapGreeter<NotAGreeter>"),
            provider_hop("NotAGreeter"),
            ChainNode::Leaf(leaf),
        ],
    )]);

    let rendered: Vec<String> = causes[0].paths[0]
        .iter()
        .map(|node| LeafCx.render_node(node))
        .collect();
    assert_eq!(
        rendered[0],
        "[CGP-E102] provider trait impl `Greeter` with context `App` for provider `WrapGreeter<NotAGreeter>`"
    );
    assert_eq!(
        rendered[1],
        "[CGP-E102] provider trait `Greeter` required of provider `NotAGreeter` with context `App`"
    );
}

// Property: a provider hop above a not-a-provider leaf for another provider keeps the impl template
//   of `CGP-E102` in the error-code catalog.
#[test]
fn a_hop_for_another_provider_above_a_not_a_provider_leaf_keeps_its_impl_form() {
    let leaf = not_a_provider("NotAGreeter");
    let causes = LeafCx.from_sub_chains([(
        leaf.clone(),
        vec![
            provider_hop("WrapGreeter<NotAGreeter>"),
            ChainNode::Leaf(leaf),
        ],
    )]);

    assert_eq!(
        LeafCx.render_node(&causes[0].paths[0][0]),
        "[CGP-E102] provider trait impl `Greeter` with context `App` for provider `WrapGreeter<NotAGreeter>`"
    );
}

// Property: a provider hop whose context is a partial value keeps the impl template of `CGP-E102`
//   above a not-a-provider leaf for the same provider (assumed from the code).
#[test]
fn a_hop_on_a_partial_context_above_a_not_a_provider_leaf_keeps_its_impl_form() {
    let leaf = not_a_provider("NotAGreeter");
    let hop = DepNode::Provider {
        trait_ref: "Greeter".to_owned(),
        subject: Subject::Partial(PartialValue {
            kind: PartialKind::Builder,
            target: "Page".to_owned(),
            marked: Vec::new(),
            optional: Vec::new(),
        }),
        provider: "NotAGreeter".to_owned(),
    };
    let causes = LeafCx.from_sub_chains([(
        leaf.clone(),
        vec![ChainNode::Hop(hop.clone()), ChainNode::Leaf(leaf)],
    )]);

    assert_eq!(causes[0].paths[0][0], ChainNode::Hop(hop));
}
