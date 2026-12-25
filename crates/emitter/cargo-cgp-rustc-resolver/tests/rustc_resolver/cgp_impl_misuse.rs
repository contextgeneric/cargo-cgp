//! Tests for which resolved failures only restate a `#[cgp_impl]` mistake that is already
//! reported.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/trait-misuse.md`. The tests of the
//! stage that reports the mistake are in `cargo-cgp-trait-misuse`.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_cause::{CanMergeCauses as _, ChainNode};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_providers::{NotAProvider, NotAProviderFix};
use cargo_cgp_rustc_resolver::RestatesCgpImplMisuse as _;
use cargo_cgp_trait_misuse::{
    CgpImplMisuse, CgpImplMisuses, ConsumerTraitInProviderImpl, DetectedCgpImplMisuse,
};
use cgp::prelude::*;

use crate::rustc_resolver::support::LeafCx;

/// A context that remembers the mistakes alone.
#[derive(HasField)]
struct TestEmitter {
    cgp_impl_misuses: CgpImplMisuses,
}

/// The context after the stage detected that `Unit`'s header names `CanGreet` in place of
/// `Greeter`.
fn detected() -> TestEmitter {
    let nowhere = ByteRange { lo: 0, hi: 0 };
    TestEmitter {
        cgp_impl_misuses: Some(vec![DetectedCgpImplMisuse {
            misuse: CgpImplMisuse::ConsumerTraitInProviderImpl(ConsumerTraitInProviderImpl {
                consumer: "CanGreet".to_owned(),
                provider: "Greeter".to_owned(),
                arguments: Vec::new(),
            }),
            self_ty: "Unit".to_owned(),
            trait_name: nowhere,
            impl_block: nowhere,
            macro_call: nowhere,
        }]),
    }
}

/// The leaf for a `provider` that does not implement `provider_trait`.
fn not_a_provider(provider: &str, provider_trait: &str) -> Leaf {
    Leaf::NotAProvider(NotAProvider {
        provider: provider.to_owned(),
        provider_trait: provider_trait.to_owned(),
        fix: NotAProviderFix::default(),
    })
}

/// A failure of `CanGreet` on `App` with `leaves` as its causes.
fn failure(leaves: Vec<Leaf>) -> Resolved {
    Resolved {
        context: "App".to_owned(),
        consumers: vec!["CanGreet".to_owned()],
        class: ResolvedClass::Consumer(ConsumerFailure),
        subject_is_context: true,
        causes: LeafCx.from_sub_chains(
            leaves
                .into_iter()
                .map(|leaf| (leaf.clone(), vec![ChainNode::<RealLeaf>::Leaf(leaf)])),
        ),
    }
}

// Property: a failure restates the mistake exactly when it has a cause and each of its causes is
//   the misused provider not providing the trait that its header should name.
#[test]
fn a_failure_restates_the_mistake_only_through_its_own_provider() {
    let emitter = detected();
    let restated = || not_a_provider("Unit", "Greeter");
    assert!(emitter.restates_cgp_impl_misuse(&failure(vec![restated()])));
    for (leaves, why) in [
        (vec![], "no cause"),
        (vec![not_a_provider("Other", "Greeter")], "another provider"),
        (vec![not_a_provider("Unit", "Runner")], "another trait"),
        (
            vec![restated(), not_a_provider("Other", "Runner")],
            "a cause of its own beside the restated one",
        ),
    ] {
        assert!(!emitter.restates_cgp_impl_misuse(&failure(leaves)), "{why}");
    }
}
