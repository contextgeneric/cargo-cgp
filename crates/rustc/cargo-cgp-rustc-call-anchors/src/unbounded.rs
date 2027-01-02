//! A consumer method called on a type parameter its generic item does not bound by the consumer.

use cargo_cgp_bounds::UnboundedParameter;
use cargo_cgp_cause::{CanMergeCauses, Causes, ChainNode, HasChainTypes, HasLeafType};
use cargo_cgp_facts::CallTrait;
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_rustc_exprs::{declared_binding_ty, local_binding, peel_hir_refs};
use cargo_cgp_rustc_handle::{HasTcx, trait_name};
use cargo_cgp_rustc_import_paths::is_in_scope_as;
use cargo_cgp_rustc_labels::label_for;
use cargo_cgp_rustc_method_calls::MethodCall;
use cargo_cgp_rustc_method_traits::{is_trait_in_scope, traits_with_method};
use cargo_cgp_rustc_render::render_ty;
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{self as hir, QPath};
use rustc_middle::ty::{self, Upcast as _};
use rustc_span::Symbol;

/// The cause of a consumer-method call whose receiver is a binding typed by a type parameter of the
/// enclosing item (`context.greet()` for `context: &Context` in `fn run<Context>`), when the item
/// does not bound the parameter by the one consumer trait in scope that declares the method. The
/// method exists only where the parameter has that bound, so the call fails for the bound alone,
/// whatever any context wires. The block is the consumer class `[CGP-E001]`, its cause a
/// [`Leaf::UnboundedParameter`] whose `help` names the bound to add, where the item can write it:
/// `impl Trait` is no name for a parameter, and the trait's own name has to be in scope at the
/// item.
///
/// `None` for any other receiver, for a parameter of an impl, which has no name for the `help` and
/// where rustc's own help writes the bound, when no consumer trait or more than one declares the
/// method, when the trait takes parameters besides `Self` (the bound to add would need arguments
/// the call does not show), or when the item already declares the bound.
#[cgp_fn]
#[uses(HasTcx<'tcx>, CanMergeCauses)]
#[use_type(
    HasLeafType.{Leaf = Leaf},
    HasChainTypes.{open ChainNode},
    CanMergeCauses.{open Causes},
)]
pub fn unbounded_receiver<'tcx>(&self, call: &MethodCall<'tcx>) -> Option<Resolved> {
    let tcx = self.tcx();
    let binding = local_binding(call.receiver)?;
    let declared = peel_hir_refs(declared_binding_ty(tcx, binding)?);
    let hir::TyKind::Path(QPath::Resolved(None, ty_path)) = declared.kind else {
        return None;
    };
    let Res::Def(DefKind::TyParam, param_did) = ty_path.res else {
        return None;
    };
    let item_did = tcx.parent(param_did);
    let item = tcx.opt_item_name(item_did)?;
    // The parameter's type is built from the item's generics: `type_of` is not defined on a type
    // parameter without a default, and the bug it reports would re-enter the diagnostic context.
    let index = tcx
        .generics_of(item_did)
        .param_def_id_to_index(tcx, param_did)?;
    let param_ty = ty::Ty::new_param(tcx, index, tcx.item_name(param_did));

    let mut consumers =
        traits_with_method(tcx, call.method)
            .into_iter()
            .filter(|&(trait_did, _, kind)| {
                kind == CallTrait::Consumer && is_trait_in_scope(tcx, call.hir_id, trait_did)
            });
    let (trait_did, _, _) = consumers.next()?;
    if consumers.next().is_some() || tcx.generics_of(trait_did).count() != 1 {
        return None;
    }
    let bounded = tcx
        .clauses_of(item_did)
        .clauses
        .iter()
        .filter_map(|&(clause, _)| clause.as_trait_clause())
        .any(|bound| bound.def_id() == trait_did && bound.skip_binder().self_ty() == param_ty);
    if bounded {
        return None;
    }

    let trait_ref = ty::TraitRef::new(tcx, trait_did, [param_ty]);
    let param = render_ty(tcx, param_ty);
    let consumer = trait_name(tcx, trait_did);
    let is_named = !tcx
        .generics_of(item_did)
        .param_at(index as usize, tcx)
        .kind
        .is_synthetic();
    // A name that another item has too comes with its path, and an import does not decide on that.
    let is_in_scope = consumer.contains("::")
        || is_in_scope_as(
            tcx,
            trait_did,
            Symbol::intern(&consumer),
            item_did.expect_local(),
        );
    let leaf = Leaf::UnboundedParameter(UnboundedParameter {
        bound: (is_named && is_in_scope).then(|| format!("{param}: {consumer}")),
        param,
        trait_name: consumer,
        item: item.to_string(),
    });
    let mut chain = Vec::new();
    if let Some(hop) = label_for(tcx, ty::Binder::dummy(trait_ref).upcast(tcx), param_ty) {
        chain.push(ChainNode::<RealLeaf>::Hop(hop));
    }
    chain.push(ChainNode::<RealLeaf>::Leaf(leaf.clone()));
    Some(Resolved {
        context: render_ty(tcx, param_ty),
        consumers: vec![trait_name(tcx, trait_did)],
        class: ResolvedClass::Consumer(ConsumerFailure),
        // A type parameter carries no wiring, so it is named plainly.
        subject_is_context: false,
        causes: self.from_sub_chains([(leaf, chain)]),
        growing: None,
    })
}
