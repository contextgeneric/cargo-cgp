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

/// Where the impl with the wrong header stands.
const MISDIRECTED: ByteRange = ByteRange { lo: 40, hi: 90 };

/// The context after the stage detected that the header of the impl at [`MISDIRECTED`] names
/// `CanGreet` in place of `Greeter`.
fn detected() -> TestEmitter {
    let nowhere = ByteRange { lo: 0, hi: 0 };
    TestEmitter {
        cgp_impl_misuses: Some(vec![DetectedCgpImplMisuse {
            misuse: CgpImplMisuse::ConsumerTraitInProviderImpl(ConsumerTraitInProviderImpl {
                consumer: "CanGreet".to_owned(),
                provider: "Greeter".to_owned(),
                arguments: Vec::new(),
            }),
            trait_name: nowhere,
            impl_block: MISDIRECTED,
            macro_call: nowhere,
        }]),
    }
}

/// The leaf for a type that does not implement `Greeter`, whose own impls with a wrong header stand
/// at `misdirected_impls`.
fn not_a_provider(misdirected_impls: &[ByteRange]) -> Leaf {
    Leaf::NotAProvider(NotAProvider {
        provider: "GreetWith<u8>".to_owned(),
        provider_trait: "Greeter".to_owned(),
        fix: NotAProviderFix {
            misdirected_impls: misdirected_impls.to_vec(),
            ..NotAProviderFix::default()
        },
    })
}

/// The leaf for a type that provides another component, and not `Runner`.
fn no_runner() -> Leaf {
    Leaf::NotAProvider(NotAProvider {
        provider: "SayBye".to_owned(),
        provider_trait: "Runner".to_owned(),
        fix: NotAProviderFix::default(),
    })
}

/// A failure of `CanGreet` on `App` with `leaves` as its causes.
fn failure(leaves: Vec<Leaf>) -> Resolved {
    Resolved {
        growing: None,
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

// Property: a failure restates the mistake exactly when it has a cause and each of its causes is a
//   type that is no provider because of impls with the mistake alone.
#[test]
fn a_failure_restates_the_mistake_only_through_its_impl() {
    let emitter = detected();
    let restated = || not_a_provider(&[MISDIRECTED]);
    assert!(emitter.restates_cgp_impl_misuse(&failure(vec![restated()])));
    let other = ByteRange { lo: 100, hi: 150 };
    for (leaves, why) in [
        (vec![], "no cause"),
        (vec![not_a_provider(&[])], "a type without such an impl"),
        (vec![not_a_provider(&[other])], "an impl without a report"),
        (
            vec![not_a_provider(&[MISDIRECTED, other])],
            "an impl without a report beside one with it",
        ),
        (
            vec![restated(), no_runner()],
            "a cause of its own beside the restated one",
        ),
    ] {
        assert!(!emitter.restates_cgp_impl_misuse(&failure(leaves)), "{why}");
    }
}
