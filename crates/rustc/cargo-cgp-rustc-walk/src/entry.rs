//! The walk's entry points, and the fold of the root node's sub-result into a `Resolved`.

use cargo_cgp_cause::{
    CanMergeCauses, CanOmitStepOfCauses, Causes, ChainNode, HasChainTypes, HasLeafType,
};
use cargo_cgp_facts::{HasObligationType, HasTyType};
use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, Leaf, ProviderFailure, Resolved,
    ResolvedClass, WrapperFailure,
};
use cargo_cgp_rustc_builder_steps::{builder_step_marker, builder_step_method};
use cargo_cgp_rustc_components::is_consumer_trait;
use cargo_cgp_rustc_data_traits::is_data_operation;
use cargo_cgp_rustc_handle::{HasTcx, trait_name, trait_ref_outside_binder};
use cargo_cgp_rustc_labels::trait_generics;
use cargo_cgp_rustc_partial::{partial_value, read_partial};
use cargo_cgp_rustc_render::render_ty;
use cargo_cgp_rustc_wired_types::carries_wiring;
use cargo_cgp_walk::{CanWalk, HasFingerprintType, HasSubResultType, SubResult};
use cargo_cgp_wiring_overflow::OverflowReason;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _};

/// The class of a walked seed, and whether its subject reads as a context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedClass {
    /// The class the diagnostic is headed with.
    pub class: ResolvedClass,
    /// Whether the seed's `Self` is named as a context.
    pub subject_is_context: bool,
}

impl SeedClass {
    /// Set `resolved`'s class and subject wording to this one.
    pub fn apply(self, resolved: &mut Resolved) {
        resolved.class = self.class;
        resolved.subject_is_context = self.subject_is_context;
    }
}

/// The class that heads the diagnostic of a walk from `top`, decided from the seed's
/// trait and its `Self`. One of CGP's extensible-data operations is a data operation. A trait with
/// a builder-step marker is a builder step. Its `Self` reads in words as a builder, or plainly as
/// the context type of an initializer. A CGP consumer trait is a consumer, whose `Self` is named as
/// a context, on a builder too. Any other trait, such as a `#[cgp_fn]` or `#[blanket_trait]`
/// blanket trait, is a wrapper. The `Self` of a data operation, a builder step, or a wrapper reads
/// as a context only when it carries wiring.
pub fn class_for<'tcx>(tcx: TyCtxt<'tcx>, top: ty::PolyTraitClause<'tcx>) -> SeedClass {
    let trait_ref = top.skip_binder().trait_ref;
    let carries = || carries_wiring(tcx, trait_ref.self_ty());
    let (class, subject_is_context) = if is_data_operation(tcx, trait_ref.def_id) {
        (
            ResolvedClass::DataOperation(DataOperationFailure),
            carries(),
        )
    } else if builder_step_marker(tcx, trait_ref.def_id).is_some() {
        let value = read_partial(tcx, trait_ref.self_ty()).map(|partial| partial_value(&partial));
        (
            ResolvedClass::BuilderStep(BuilderStepFailure { value }),
            carries(),
        )
    } else if is_consumer_trait(tcx, trait_ref.def_id) {
        (ResolvedClass::Consumer(ConsumerFailure), true)
    } else {
        (ResolvedClass::Wrapper(WrapperFailure), carries())
    };
    SeedClass {
        class,
        subject_is_context,
    }
}

/// Walk the dependency graph of `top`, the **real consumer-trait obligation** `Ctx:
/// ConsumerTrait<Params…>` the failure stands for, not a `CanUseComponent` wrapper, and, for each
/// distinct terminal unmet bound it bottoms out on, return that leaf with its rendered dependency
/// chain. The walk descends the consumer trait to its provider trait and on to the provider's real
/// `where` bounds, never through `IsProviderFor`. `None` when no branch reaches a resolvable leaf,
/// and for a seed holding a type parameter.
///
/// The result has the class of a consumer trait, on a context. A caller whose seed may be of
/// another kind of trait applies [`class_for`].
///
/// The descent is memoized at **every node** through the context's cache: one CGP mistake surfaces
/// the same failure at many sites (all seeding the same obligation), and a shared trait is a
/// diamond reached from several parents, so each distinct obligation is resolved once and reused.
/// See `cgp-knowledge-base/cargo-cgp/implementation/cached-dependency-resolution.md`.
///
/// Precondition: that of [`resolve_seed`](CanWalk::resolve_seed) on the compiler's paths.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ComputeLeaves<'tcx>)]
pub fn resolve_leaves<'tcx>(&self, top: ty::PolyTraitClause<'tcx>) -> Option<Resolved> {
    let tcx = self.tcx();
    // Erase the seed's free regions up front, exactly as every descendant obligation is erased by
    // [`impl_where_obligations`]. A lifetime-parameterized check entry (`(Life<'a>, str)`) seeds an
    // obligation carrying the check impl's own `'a`, and leaving it unerased would make the seed
    // the one chain entry whose `self_ty == context` comparisons fail, mislabeling the consumer
    // node.
    let top = tcx.erase_and_anonymize_regions(top);
    let context = trait_ref_outside_binder(tcx, top).self_ty();
    self.compute_leaves(top, context)
}

/// Walk the dependency graph of `top`, the provider obligation `Provider: ProviderTrait<Ctx, …>` a
/// `#[check_providers]` entry or a call to the provider's own method asserts, with `context` as the
/// walk's root context. The result is the provider class: its trait is the provider trait (named
/// without the provider and the context), and its class holds that provider. `None` when no branch
/// reaches a resolvable leaf, and for a seed holding a type parameter.
///
/// Precondition: that of [`resolve_seed`](CanWalk::resolve_seed) on the compiler's paths.
#[cgp_fn]
#[uses(HasTcx<'tcx>, ComputeLeaves<'tcx>)]
pub fn resolve_provider_leaves<'tcx>(
    &self,
    top: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> Option<Resolved> {
    let tcx = self.tcx();
    let top = tcx.erase_and_anonymize_regions(top);
    let context = tcx.erase_and_anonymize_regions(context);
    let mut resolved = self.compute_leaves(top, context)?;
    let top_ref = top.skip_binder().trait_ref;
    resolved.consumers = vec![format!(
        "{}{}",
        trait_name(tcx, top_ref.def_id),
        trait_generics(tcx, top_ref, 2)
    )];
    resolved.class = ResolvedClass::Provider(ProviderFailure {
        provider: render_ty(tcx, top_ref.self_ty()),
    });
    Some(resolved)
}

/// Why the compiler reports an overflow on `top`, whose lookup runs in the wiring of `context`, as
/// the end of its walk shows ([`overflow_reason`](SubResult::overflow_reason)):
///
/// - **The lookup never resolves** when a guard cut the walk. The walk then met the obligation
///   again (a cycle in the wiring), or only ever larger ones (a lookup that grows).
/// - **The overflow follows from an error** when the walk found no cause and ended at a type that
///   the compiler could not resolve.
/// - **`None`** for any other walk, such as one that reached a limit without a sign that the lookup
///   grows, and for a seed holding a type parameter.
///
/// Precondition: that of [`resolve_seed`](CanWalk::resolve_seed) on the compiler's paths.
#[cgp_fn]
#[uses(HasTcx<'tcx>, CanWalk)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasLeafType.{Leaf = Leaf},
    HasChainTypes.{open ChainNode},
    HasFingerprintType.Fingerprint,
    HasSubResultType.{open SubResult},
)]
pub fn walk_overflow<'tcx>(
    &self,
    top: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> Option<OverflowReason> {
    let tcx = self.tcx();
    // A lifetime parameter, which `has_param` counts as well, does not choose the wiring.
    let top = tcx.erase_and_anonymize_regions(top);
    let context = tcx.erase_and_anonymize_regions(context);
    // As in `compute_leaves`: under an empty parameter environment the walk cannot read the
    // wiring of a seed holding a type parameter, so a cut would name a provider it never found.
    if top.has_param() {
        return None;
    }
    self.resolve_seed(top, context).overflow_reason()
}

/// Fold the root node's owned sub-causes into a [`Resolved`]: group by leaf into one
/// [`Cause`](cargo_cgp_cause::Cause) per distinct root cause, each holding every path that reaches
/// it (so a shared trait's diamond survives to the renderer). The paths are merged into one graph
/// when the causes are rendered, not here. `top` is already region-erased and `context` is its self
/// type. `None` for a seed holding a type parameter, as well as for a walk that reaches no
/// resolvable leaf.
///
/// Precondition: that of [`resolve_seed`](CanWalk::resolve_seed) on the compiler's paths.
#[cgp_fn]
#[uses(HasTcx<'tcx>, CanWalk, CanMergeCauses, CanOmitStepOfCauses)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasLeafType.{Leaf = Leaf},
    HasChainTypes.{open ChainNode},
    CanMergeCauses.{open Causes},
    HasFingerprintType.Fingerprint,
    HasSubResultType.{open SubResult},
)]
pub fn compute_leaves<'tcx>(
    &self,
    top: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> Option<Resolved> {
    let tcx = self.tcx();
    // The walk solves under an empty parameter environment, where the solver does not prove a
    // wiring lookup that names the seed's type parameter, so the walk would blame wiring that
    // exists.
    if top.has_param() {
        return None;
    }
    let sub = self.resolve_seed(top, context);

    // One cause per distinct leaf; a leaf reached by several paths keeps each path, so the graph
    // can render the convergence rather than dropping every path but the first.
    let mut causes = self.from_sub_chains(sub.causes.into_iter().map(|sc| (sc.leaf, sc.path)));

    if causes.is_empty() {
        return None;
    }

    // A builder step whose own call fails cannot set a field before it runs. The help of each
    // unset field therefore leaves it out, while a field set twice still names it.
    let top_ref = top.skip_binder().trait_ref;
    if let Some(step) = builder_step_method(tcx, top_ref.def_id) {
        self.omit_step_of_causes(&mut causes, &step);
    }

    // The consumer trait is the seed obligation's own trait, named straight off its `DefId` with
    // its parameters reattached from the obligation's arguments, with no marker, no name map, no
    // `IsProviderFor`. The `DefId` is exact, so two same-named components in different modules
    // cannot be confused.
    let consumer = format!(
        "{}{}",
        trait_name(tcx, top_ref.def_id),
        trait_generics(tcx, top_ref, 1)
    );

    Some(Resolved {
        context: context.to_string(),
        consumers: vec![consumer],
        // The class defaults to a consumer's, which a caller replaces for another kind of seed.
        class: ResolvedClass::Consumer(ConsumerFailure),
        // The subject is the checked context itself.
        subject_is_context: true,
        causes,
        growing: sub.growing,
    })
}
