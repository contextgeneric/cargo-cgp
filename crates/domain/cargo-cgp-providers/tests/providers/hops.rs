//! The provider hop above the cause that a type is no provider, which the merge of causes rewords.

use cargo_cgp_cause::{CanMergeCauses as _, DepNode, RenderNode as _, Subject};
use cargo_cgp_partial::{PartialKind, PartialValue};
use cargo_cgp_providers::{NotAProvider, NotAProviderFix};

use super::support::{ChainNode, DomainCx, Leaf};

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
    let causes = DomainCx.from_sub_chains([(
        leaf.clone(),
        vec![
            provider_hop("WrapGreeter<NotAGreeter>"),
            provider_hop("NotAGreeter"),
            ChainNode::Leaf(leaf),
        ],
    )]);

    let rendered: Vec<String> = causes[0].paths[0]
        .iter()
        .map(|node| DomainCx.render_node(node))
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
    let causes = DomainCx.from_sub_chains([(
        leaf.clone(),
        vec![
            provider_hop("WrapGreeter<NotAGreeter>"),
            ChainNode::Leaf(leaf),
        ],
    )]);

    assert_eq!(
        DomainCx.render_node(&causes[0].paths[0][0]),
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
    let causes = DomainCx.from_sub_chains([(
        leaf.clone(),
        vec![ChainNode::Hop(hop.clone()), ChainNode::Leaf(leaf)],
    )]);

    assert_eq!(causes[0].paths[0][0], ChainNode::Hop(hop));
}
