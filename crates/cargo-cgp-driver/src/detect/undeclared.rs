//! Reading from the compiler what the decisions on an undeclared trait and an inner provider ask,
//! and detecting a `#[cgp_builder]` body that calls a step before the step that produces its input
//! (`[CGP-E072]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md` and
//! `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

use cargo_cgp_builder_mistakes::CompositeStepOutOfOrder;
use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_undeclared_traits::{
    BlanketTraitRecognizer, BlanketTraitRecognizerComponent, BodyCall, BodyCallLister,
    BodyCallListerComponent, BoundedTypeLister, BoundedTypeListerComponent, DefinitionLocator,
    DefinitionLocatorComponent, FixedArgumentReader, FixedArgumentReaderComponent,
    HasBodyCallTypes, HasCallType, ImplHeader, ImplHeaderReader, ImplHeaderReaderComponent,
    ImplParamFinder, ImplParamFinderComponent, ReceiverType, ReceiverTypeReader,
    ReceiverTypeReaderComponent, TraitBoundPrinter, TraitBoundPrinterComponent, TraitFunction,
    TraitFunctionLister, TraitFunctionListerComponent, TraitParam, TraitParamLister,
    TraitParamListerComponent, TypeParamNamer, TypeParamNamerComponent, WrittenType,
};
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{self as hir, Expr, ExprKind, HirId, QPath};
use rustc_middle::ty::print::{PrintTraitRefExt as _, with_forced_trimmed_paths};
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;
use rustc_span::{Span, Symbol};

use crate::resolve::query::{
    CallAt, HasTcx, RustcFactTypes, binding_let_annotation, builder_step_marker,
    builder_step_method, call_fixed_arguments, calls_at, enclosing_trait_impl, is_blanket_trait,
    is_cgp_builder_impl, local_binding, param_declared_input, peel_hir_refs, trait_items_named,
    traits_with_method,
};

/// Reads the calls off the bodies in the HIR.
#[cgp_impl(new ReadCallsFromHir)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasCallType.{Call = HirId},
    HasBodyCallTypes.{open BodyCall},
)]
impl<'tcx> BodyCallLister {
    fn body_calls_at(&self, caret: Span) -> Vec<BodyCall> {
        let tcx = self.tcx();
        calls_at(tcx, caret)
            .map(|found| {
                let (call, segment, qualifier) = match found {
                    CallAt::Method {
                        hir_id, segment, ..
                    } => (hir_id, segment, None),
                    CallAt::TypeRelative {
                        hir_id,
                        qself,
                        segment,
                        ..
                    } => (hir_id, segment, Some(written_type(qself))),
                };
                let owner = tcx.hir_enclosing_body_owner(call);
                BodyCall {
                    call,
                    function: segment.ident.name.to_string(),
                    qualifier,
                    impl_did: enclosing_trait_impl(tcx, owner.to_def_id()),
                }
            })
            .collect()
    }
}

/// Reads the declaration of the receiver's binding, an annotation in the HIR or a parameter in the
/// signature of its function.
#[cgp_impl(new ReadReceiverBinding)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCallType.{Call = HirId},
    HasBodyCallTypes.{open ReceiverType},
)]
impl<'tcx> ReceiverTypeReader {
    fn receiver_type(&self, call: Call) -> ReceiverType {
        let tcx = self.tcx();
        let binding = match tcx.hir_expect_expr(call).kind {
            ExprKind::MethodCall(_, receiver, _, _) => local_binding(receiver),
            _ => None,
        };
        let Some(binding) = binding else {
            return ReceiverType::Unread;
        };
        if let Some(annotation) = binding_let_annotation(tcx, binding) {
            return ReceiverType::Annotated(written_type(peel_hir_refs(annotation)));
        }
        match param_declared_input(tcx, binding) {
            Some(declared) => ReceiverType::Parameter(declared.peel_refs()),
            None => ReceiverType::Unread,
        }
    }
}

/// Reads the impl's trait reference.
#[cgp_impl(new ReadImplTraitRef)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasBodyCallTypes.{open ImplHeader},
)]
impl<'tcx> ImplHeaderReader {
    fn impl_header(&self, impl_did: DefId) -> ImplHeader {
        let trait_ref = self.tcx().impl_trait_ref(impl_did).skip_binder();
        ImplHeader {
            trait_did: trait_ref.def_id,
            self_type: trait_ref.self_ty(),
            // The arguments begin with `Self`.
            first_argument: trait_ref.args.types().nth(1),
        }
    }
}

/// Reads the trait clauses of the impl.
#[cgp_impl(new ReadImplClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> BoundedTypeLister {
    fn types_bounded_by(&self, impl_did: DefId, trait_did: DefId) -> Vec<Ty> {
        self.tcx()
            .clauses_of(impl_did)
            .clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_trait_clause())
            .map(|bound| bound.skip_binder().trait_ref)
            .filter(|trait_ref| trait_ref.def_id == trait_did)
            .map(|trait_ref| trait_ref.self_ty())
            .collect()
    }
}

/// Reads the name off the compiler's type.
#[cgp_impl(new NameParamByKind)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TypeParamNamer {
    fn type_param_name(&self, ty: Ty) -> Option<String> {
        match ty.kind() {
            ty::Param(param) => Some(param.name.to_string()),
            _ => None,
        }
    }
}

/// Finds the parameter among the impl's generics.
#[cgp_impl(new FindAmongImplGenerics)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ImplParamFinder {
    fn impl_param(&self, impl_did: DefId, param: DefId) -> Option<Ty> {
        let tcx = self.tcx();
        let generics = tcx.generics_of(impl_did);
        let index = generics.param_def_id_to_index(tcx, param)?;
        tcx.mk_param_from_def(generics.param_at(index as usize, tcx))
            .as_type()
    }
}

/// Recognizes a blanket trait by the impls of its trait, as [`is_blanket_trait`] does.
#[cgp_impl(new RecognizeBlanketByImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> BlanketTraitRecognizer {
    fn is_blanket_trait(&self, trait_did: DefId) -> bool {
        is_blanket_trait(self.tcx(), trait_did)
    }
}

/// Searches every trait for a function of the name.
#[cgp_impl(new SearchTraitFunctions)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasBodyCallTypes.{open TraitFunction})]
impl<'tcx> TraitFunctionLister {
    fn trait_functions(&self, name: &str) -> Vec<TraitFunction> {
        let tcx = self.tcx();
        trait_items_named(tcx, Symbol::intern(name), |item| {
            matches!(item.kind, ty::AssocKind::Fn { .. })
        })
        .map(|(trait_did, function)| TraitFunction {
            trait_did,
            function,
            has_receiver: tcx.associated_item(function).is_method(),
        })
        .collect()
    }
}

/// Reads the span that the compiler points a message at.
#[cgp_impl(new ReadDefSpan)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span})]
impl<'tcx> DefinitionLocator {
    fn definition_span(&self, item: DefId) -> Span {
        self.tcx().def_span(item)
    }
}

/// Reads the trait's own generics.
#[cgp_impl(new ReadTraitGenerics)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> TraitParamLister {
    fn trait_params(&self, trait_did: DefId) -> Vec<TraitParam> {
        // The parameters begin with `Self`.
        let params = self.tcx().generics_of(trait_did).own_params.iter().skip(1);
        params
            .map(|param| TraitParam {
                name: param.name.to_string(),
                is_type: matches!(param.kind, ty::GenericParamDefKind::Type { .. }),
            })
            .collect()
    }
}

/// Unifies the call with the function's signature, as [`call_fixed_arguments`] does.
#[cgp_impl(new UnifyCallWithSignature)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCallType.{Call = HirId},
)]
impl<'tcx> FixedArgumentReader {
    fn fixed_arguments(
        &self,
        call: Call,
        function: DefId,
        leading: &[Ty],
        skip_receiver: bool,
    ) -> Vec<Option<Ty>> {
        let tcx = self.tcx();
        let args = call_arguments(tcx, call);
        let params = &tcx.generics_of(tcx.parent(function)).own_params[leading.len()..];
        call_fixed_arguments(
            tcx,
            function,
            leading,
            args,
            usize::from(skip_receiver),
            params,
        )
    }
}

/// Prints the trait reference under `with_forced_trimmed_paths!`, with its own parameters in place
/// of `Self` and of each argument that is not given.
#[cgp_impl(new PrintTraitRefTrimmed)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TraitBoundPrinter {
    fn print_trait_bound(&self, trait_did: DefId, arguments: &[Option<Ty>]) -> String {
        let tcx = self.tcx();
        let args = ty::GenericArgs::for_item(tcx, trait_did, |param, _| {
            // The parameters begin with `Self`.
            let given = (param.index as usize)
                .checked_sub(1)
                .and_then(|index| arguments[index]);
            given.map_or_else(|| tcx.mk_param_from_def(param), Into::into)
        });
        let trait_ref = ty::TraitRef::new(tcx, trait_did, args);
        with_forced_trimmed_paths!(trait_ref.print_only_trait_path().to_string())
    }
}

/// What `written` names.
fn written_type<'tcx>(written: &hir::Ty<'_>) -> WrittenType<RustcFactTypes<'tcx>> {
    let hir::TyKind::Path(QPath::Resolved(_, path)) = written.kind else {
        return WrittenType::<RustcFactTypes<'tcx>>::Other;
    };
    match path.res {
        Res::Def(DefKind::TyParam, param) => WrittenType::<RustcFactTypes<'tcx>>::Param(param),
        Res::Def(..) => WrittenType::<RustcFactTypes<'tcx>>::Definition,
        Res::SelfTyAlias { alias_to, .. } => {
            WrittenType::<RustcFactTypes<'tcx>>::ImplSelf(alias_to)
        }
        _ => WrittenType::<RustcFactTypes<'tcx>>::Other,
    }
}

/// The arguments that `call` writes, without the receiver of a method.
fn call_arguments<'tcx>(tcx: TyCtxt<'tcx>, call: HirId) -> &'tcx [Expr<'tcx>] {
    match tcx.hir_expect_expr(call).kind {
        ExprKind::MethodCall(_, _, args, _) | ExprKind::Call(_, args) => args,
        _ => &[],
    }
}

/// Recognize a `#[cgp_builder]` body that calls a builder step too early, or return `None` for any
/// other failure. The call runs the step on one of the chain's intermediate outputs before the step
/// that produces it. The `#[use_builder]` chain lowers to the impl's `where` clauses:
/// `Self: BuildConfig<Output = WithConfig>` and `WithConfig: BuildDatabase<Output = Built>`. A call
/// of `build_database` on `self` then fails. The clauses name the step whose output it needs.
///
/// Postcondition: `Some` only when all of these hold:
/// - the call sits in an impl that `#[cgp_builder]` lowered;
/// - a clause of the impl bounds some type `T` by a builder step's trait that declares the called
///   method;
/// - another clause makes `T` the `Output` of a builder step with one method.
///
/// The first such pair decides, in the order of `traits_with_method` and then of the impl's
/// clauses. `Self` is not the `Output` of any step, so a step bound on `Self` never pairs.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.
pub fn detect_composite_step_out_of_order<'tcx>(
    tcx: TyCtxt<'tcx>,
    primary_span: Span,
) -> Option<CompositeStepOutOfOrder> {
    let (method, call) = calls_at(tcx, primary_span)
        .map(|call| match call {
            CallAt::Method {
                hir_id, segment, ..
            }
            | CallAt::TypeRelative {
                hir_id, segment, ..
            } => (segment.ident.name, hir_id),
        })
        .last()?;
    let owner = tcx.hir_enclosing_body_owner(call);
    let impl_did = enclosing_trait_impl(tcx, owner.to_def_id())?;
    if !is_cgp_builder_impl(tcx, impl_did) {
        return None;
    }
    let clauses = tcx.clauses_of(impl_did).clauses;
    // The step whose `Output` the chain names as `input`.
    let producer_of = |input: Ty<'tcx>| {
        clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_projection_clause())
            .map(|projection| projection.skip_binder())
            .filter(|projection| projection.term.as_type() == Some(input))
            .find_map(|projection| {
                builder_step_method(tcx, projection.projection_term.trait_ref(tcx).def_id)
            })
    };
    traits_with_method(tcx, method)
        .into_iter()
        // A composite's own `where` clause may bound an output by a trait that is not a step. The
        // chain does not run that trait's method.
        .filter(|&(trait_did, _, _)| builder_step_marker(tcx, trait_did).is_some())
        .find_map(|(trait_did, _, _)| {
            // Each type the chain runs this step on, a type the impl bounds by its trait.
            clauses
                .iter()
                .filter_map(|(clause, _)| clause.as_trait_clause())
                .map(|bound| bound.skip_binder().trait_ref)
                .filter(|trait_ref| trait_ref.def_id == trait_did)
                .find_map(|trait_ref| {
                    let input = trait_ref.self_ty();
                    Some(CompositeStepOutOfOrder {
                        step: method.to_string(),
                        input: input.to_string(),
                        producer: producer_of(input)?,
                    })
                })
        })
}
