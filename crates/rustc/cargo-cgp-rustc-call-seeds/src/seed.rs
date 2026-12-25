//! Building the seed obligation by unifying the call against the method's signature.

use cargo_cgp_rustc_exprs::{ExprTyper, unify_call_inputs};
use cargo_cgp_rustc_solver::unknowns_to_placeholders;
use rustc_hir::Expr;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::{self, Ty, TyCtxt, TypingMode, Upcast as _};
use rustc_span::DUMMY_SP;
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

/// How a call passes its arguments, and how their types are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallForm {
    /// A method call on a consumer or blanket trait (`app.greet(…)`): the arguments follow the
    /// `self` input.
    Method,
    /// A method call on one of CGP's extensible-data traits (`builder.build_field(…)`): the
    /// arguments follow the `self` input, as for [`CallForm::Method`].
    DataMethod,
    /// A type-relative call (`Shape::from_variant(…)` on a data operation, `Provider::compute(…)`
    /// on a provider trait): the arguments are every input, `Self` named by the path.
    Path,
}

/// Build the seed obligation `Ctx: Consumer<…>` by unifying the call's arguments against the
/// method's own declared signature, with no calling convention assumed; the signature's own use of
/// the trait's generics decides what each argument's type pins down (see
/// `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/expression-typer.md` for the
/// rationale). Every parameter of the method's item starts as a fresh inference variable; `Self` is
/// pinned to the recovered context; each argument whose type [`ExprTyper`] reads is unified with
/// its declared input; and each parameter left unconstrained is folded into a rigid
/// [placeholder](Ty::new_placeholder) the walk treats as unknown ([`unknowns_to_placeholders`]).
/// Every lifetime is erased. `None` when the consumer carries a const parameter, which this
/// recovery cannot supply.
///
/// Precondition: `method_did` is a function that the trait `consumer_did` declares.
pub fn seed_from_call<'tcx>(
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
    consumer_did: DefId,
    method_did: DefId,
    args: &[Expr<'tcx>],
    form: CallForm,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let param_env = ty::ParamEnv::empty();
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);

    // Fresh variables for the method's whole item: for an associated fn the parent trait's
    // parameters come first, `Self` at index 0, then pin `Self` to the recovered context.
    let method_args = infcx.fresh_args_for_item(DUMMY_SP, method_did);
    ocx.eq(
        &ObligationCause::dummy(),
        param_env,
        method_args.type_at(0),
        context,
    )
    .ok()?;

    // A method call's `inputs()[0]` is the `self` receiver, already pinned above, so its arguments
    // line up with the declared inputs from position 1; a path call's arguments are every input.
    // A written type that does not unify leaves its parameter unknown: the seed is gated on
    // failing, and the walk reports nothing it cannot prove.
    let skip = usize::from(form != CallForm::Path);
    let typer = ExprTyper::new(&infcx);
    unify_call_inputs(&ocx, method_did, method_args, args, skip, |arg| {
        typer.ty(arg)
    });
    // Propagate what the unifications imply before the variables are read back.
    let _ = ocx.try_evaluate_obligations();

    // Read the trait's parameters back out of the method args, each unresolved remainder folded
    // into a rigid placeholder so the seed can cross into the walk's fresh inference contexts.
    let mut seed_args: Vec<ty::GenericArg<'tcx>> = vec![context.into()];
    for param in &tcx.generics_of(consumer_did).own_params[1..] {
        match param.kind {
            ty::GenericParamDefKind::Type { .. } => {
                let var = method_args.type_at(param.index as usize);
                let resolved = infcx.deeply_resolve_ignoring_regions(var);
                seed_args.push(unknowns_to_placeholders(tcx, resolved).into());
            }
            // A lifetime parameter is erased everywhere in the walk; supply it erased here too.
            ty::GenericParamDefKind::Lifetime => seed_args.push(tcx.lifetimes.re_erased.into()),
            ty::GenericParamDefKind::Const { .. } => return None,
        }
    }
    let trait_ref = ty::TraitRef::new(tcx, consumer_did, seed_args);
    let seed: ty::PolyTraitClause<'tcx> = ty::Binder::dummy(trait_ref).upcast(tcx);
    // Erase the region variables the fresh args and written references minted, so nothing of this
    // inference context leaks into the walk's.
    Some(tcx.erase_and_anonymize_regions(seed))
}
