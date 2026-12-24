//! Tests for what the `#[cgp_impl]` misuse stage claims once it has detected a mistake.
//!
//! The stage reshapes the `E0107` on the misused trait name and drops the errors that follow from
//! the mistake. The fixtures under `tests/ui/lowering/wrong-component-half/` pin the errors rustc
//! reports for it. These tests cover the inputs that no fixture reaches, over a mistake built by
//! hand (`cgp-knowledge-base/cargo-cgp/implementation/reshapes/trait-misuse.md`).

use cargo_cgp_cause::{CanMergeCauses as _, ChainNode};
use cargo_cgp_claim::Claim;
use cargo_cgp_driver::detect::DetectedCgpImplMisuse;
use cargo_cgp_driver::emitter::{CgpImplMisuseStage, ReadDiagInner, RestatesCgpImplMisuse};
use cargo_cgp_driver::emitter_context::BuildRustcCx;
use cargo_cgp_driver::resolve::cache::ResolveCache;
use cargo_cgp_driver::resolve::query::{ReadRangeOfSpan, byte_range};
use cargo_cgp_facts::{ByteRangeReaderComponent, SpanTypeProviderComponent};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_plan::ClassPlannerComponent;
use cargo_cgp_providers::{NotAProvider, NotAProviderFix};
use cargo_cgp_rustc_testing::with_source;
use cargo_cgp_stage::{
    CanEditBuffer, CanRunStage, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilderComponent, MessageSearcherComponent, Reshape, StageComponent,
};
use cargo_cgp_trait_misuse::{CgpImplMisuse, ConsumerTraitInProviderImpl};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_errors::codes::{E0277, E0308};
use rustc_errors::{DiagInner, ErrCode, Level, MultiSpan};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::driver::leaf_cx::LeafCx;

/// The source the spans point into: the attribute, the impl, its header's trait name, and the `x`
/// of its body.
const SOURCE: &str = "#[cgp_impl(Unit)] impl CanGreet for Unit { x }";
const ATTRIBUTE: (u32, u32) = (0, 17);
const IMPL: (u32, u32) = (18, 46);
const TRAIT_NAME: (u32, u32) = (23, 31);
const BODY: (u32, u32) = (43, 44);

/// A context that runs the misuse stage alone.
#[derive(HasField)]
struct TestEmitter {
    cgp_impl_misuses: Option<Vec<DetectedCgpImplMisuse>>,
    resolve_cache: ResolveCache,
}

delegate_components! {
    TestEmitter {
        DiagnosticTypeProviderComponent: UseType<DiagInner>,
        SpanTypeProviderComponent: UseType<Span>,
        [DiagnosticReaderComponent, MessageSearcherComponent]: ReadDiagInner,
        ByteRangeReaderComponent: ReadRangeOfSpan,
        FactCxBuilderComponent: BuildRustcCx,
        ClassPlannerComponent: SharedWordings,
        StageComponent: CgpImplMisuseStage,
    }
}

impl CanEditBuffer for TestEmitter {
    fn drop_where(&mut self, _is_sibling: &dyn Fn(&DiagInner) -> bool) {
        unreachable!("no test here reshapes the misused header's own error");
    }

    fn reshape_first(
        &mut self,
        _is_use: &dyn Fn(&DiagInner) -> bool,
        _reshape: Reshape<Self>,
    ) -> Option<Span> {
        unreachable!("the misuse stage reshapes no buffered diagnostic");
    }
}

impl TestEmitter {
    /// The stage's claim on `diag`, without a compiler handle.
    fn run(&mut self, diag: &DiagInner) -> Option<Claim<Reshape<Self>>> {
        self.run_stage(None::<TyCtxt<'_>>, diag)
    }
}

/// The context after the stage detected that `Unit`'s header names `CanGreet` in place of
/// `Greeter`.
fn detected(span: &dyn Fn((u32, u32)) -> Span) -> TestEmitter {
    TestEmitter {
        cgp_impl_misuses: Some(vec![DetectedCgpImplMisuse {
            misuse: CgpImplMisuse::ConsumerTraitInProviderImpl(ConsumerTraitInProviderImpl {
                consumer: "CanGreet".to_owned(),
                provider: "Greeter".to_owned(),
                arguments: Vec::new(),
            }),
            self_ty: "Unit".to_owned(),
            trait_name: byte_range(span(TRAIT_NAME)),
            impl_block: byte_range(span(IMPL)),
            macro_call: byte_range(span(ATTRIBUTE)),
        }]),
        resolve_cache: ResolveCache::new(),
    }
}

/// An error with `code` and `message` at `caret`.
fn error(code: ErrCode, message: &str, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message.to_owned());
    diag.code = Some(code);
    diag.span = MultiSpan::from_span(caret);
    diag
}

// Property: only an `E0107` at the misused trait name is reshaped. An error at the same caret that
//   does not follow from the mistake is left to the later stages: one of another code, or an
//   `E0308` that does not name `__Context__`.
#[test]
fn another_code_at_the_trait_name_is_left() {
    with_source(SOURCE, |_, span| {
        let diag = error(E0277, "the trait bound is not satisfied", span(TRAIT_NAME));
        assert_eq!(detected(span).run(&diag), None, "an `E0277` is no sibling");
        let diag = error(E0308, "mismatched types", span(TRAIT_NAME));
        assert_eq!(detected(span).run(&diag), None, "nor is a plain `E0308`");
    });
}

// Property: an `E0308` in the misused impl is dropped when its main message names `__Context__`, as
//   when one of its notes does.
#[test]
fn a_mismatch_whose_message_names_the_context_is_dropped() {
    with_source(SOURCE, |_, span| {
        let diag = error(E0308, "expected `__Context__`, found `u32`", span(BODY));
        assert_eq!(detected(span).run(&diag), Some(Claim::Drop));
    });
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
    with_source(SOURCE, |_, span| {
        let emitter = detected(span);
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
    });
}
