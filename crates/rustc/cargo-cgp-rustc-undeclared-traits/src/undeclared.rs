//! Reading from the compiler what the decisions on an undeclared trait and an inner provider ask.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md`.

use cargo_cgp_facts::{HasBodyCallTypes, HasCallType, HasDefIdType, HasTyType, WrittenType};
use cargo_cgp_rustc_blanket_traits::is_blanket_trait;
use cargo_cgp_rustc_bodies::written_type;
use cargo_cgp_rustc_exprs::{
    binding_let_annotation, call_fixed_arguments, local_binding, param_declared_input,
    peel_hir_refs,
};
use cargo_cgp_rustc_handle::{HasTcx, trait_path_named};
use cargo_cgp_rustc_method_traits::{is_trait_in_scope, trait_items_named};
use cargo_cgp_undeclared_traits::{
    BlanketTraitRecognizer, BlanketTraitRecognizerComponent, CallScopeReader,
    CallScopeReaderComponent, FixedArgumentReader, FixedArgumentReaderComponent, HasReceiverType,
    HasTraitFunctionType, HeaderArgumentReader, HeaderArgumentReaderComponent, HeldTypeRecognizer,
    HeldTypeRecognizerComponent, ImplParamFinder, ImplParamFinderComponent, ReceiverType,
    ReceiverTypeReader, ReceiverTypeReaderComponent, TraitBoundPrinter, TraitBoundPrinterComponent,
    TraitFunction, TraitFunctionLister, TraitFunctionListerComponent,
};
use cgp::prelude::*;
use rustc_hir::{Expr, ExprKind, HirId};
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::Symbol;
use rustc_span::def_id::DefId;

/// Reads the declaration of the receiver's binding, an annotation in the HIR or a parameter in the
/// signature of its function.
#[cgp_impl(new ReadReceiverBinding)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCallType.{Call = HirId},
    HasBodyCallTypes.{open WrittenType},
    HasReceiverType.{open ReceiverType},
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

/// Searches the type and its arguments, at every depth.
#[cgp_impl(new SearchTypeArguments)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> HeldTypeRecognizer {
    fn holds_type(&self, ty: Ty, held: Ty) -> bool {
        ty.walk().any(|part| part.as_type() == Some(held))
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
#[use_type(HasDefIdType.{DefId = DefId}, HasTraitFunctionType.{open TraitFunction})]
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

/// Asks the compiler for the traits that its name resolution found in scope at the call. They are
/// recorded for a method call, and otherwise for the path that is called or passed on.
#[cgp_impl(new ReadTraitsInScope)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasCallType.{Call = HirId})]
impl<'tcx> CallScopeReader {
    fn is_in_scope_at(&self, trait_did: DefId, call: Call) -> bool {
        let tcx = self.tcx();
        let scope = match tcx.hir_expect_expr(call).kind {
            ExprKind::Call(callee, _) => callee.hir_id,
            _ => call,
        };
        is_trait_in_scope(tcx, scope, trait_did)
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

/// Reads the arguments of the impl's trait reference.
#[cgp_impl(new ReadTraitRefArguments)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> HeaderArgumentReader {
    fn header_arguments(&self, impl_did: DefId) -> Vec<Ty> {
        let trait_ref = self
            .tcx()
            .impl_trait_ref(impl_did)
            .instantiate_identity()
            .skip_norm_wip();
        // The arguments begin with `Self`.
        trait_ref.args.types().skip(2).collect()
    }
}

/// Writes the trait reference as [`trait_path_named`] does, with the trait's own parameters in
/// place of `Self` and of each argument that is not given.
#[cgp_impl(new PrintTraitRefTrimmed)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TraitBoundPrinter {
    fn print_trait_bound(
        &self,
        trait_did: DefId,
        name: Option<&str>,
        arguments: &[Option<Ty>],
    ) -> String {
        let tcx = self.tcx();
        let args = ty::GenericArgs::for_item(tcx, trait_did, |param, _| {
            // The parameters begin with `Self`.
            let given = (param.index as usize)
                .checked_sub(1)
                .and_then(|index| arguments[index]);
            given.map_or_else(|| tcx.mk_param_from_def(param), Into::into)
        });
        let trait_ref = ty::TraitRef::new(tcx, trait_did, args);
        trait_path_named(trait_ref, name)
    }
}

/// The arguments that `call` writes, without the receiver of a method. There are none for an
/// expression that is no call.
fn call_arguments<'tcx>(tcx: TyCtxt<'tcx>, call: HirId) -> &'tcx [Expr<'tcx>] {
    match tcx.hir_expect_expr(call).kind {
        ExprKind::MethodCall(_, _, args, _) | ExprKind::Call(_, args) => args,
        _ => &[],
    }
}
