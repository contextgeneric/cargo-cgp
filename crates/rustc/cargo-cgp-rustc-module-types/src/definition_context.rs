//! Reading from the compiler which type parameters are the contexts of a definition.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_module_types::{
    DefinitionContextReader, DefinitionContextReaderComponent, DefinitionContexts,
};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_macro_impls::is_cgp_definition_impl;
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{GenericArg, GenericParamKind, Impl, ItemKind, QPath, Ty, TyKind};
use rustc_span::Span;

/// Reads the header of the impl in the HIR.
#[cgp_impl(new ReadImplHeader)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasSpanType.{Span = Span})]
impl<'tcx> DefinitionContextReader {
    fn definition_contexts_at(&self, caret: Span) -> Option<DefinitionContexts> {
        let tcx = self.tcx();
        // The place of a name in a macro's text is outside of the body, and the macro's call is
        // not.
        let place = caret.source_callsite();
        tcx.hir_body_owners().find_map(|owner| {
            let impl_did = tcx.opt_local_parent(owner)?;
            let holds_place = || tcx.hir_body_owned_by(owner).value.span.contains(place);
            // A closure is an owner too, and the function around it holds the place as well.
            if !matches!(tcx.def_kind(impl_did), DefKind::Impl { .. }) || !holds_place() {
                return None;
            }
            let ItemKind::Impl(imp) = tcx.hir_expect_item(impl_did).kind else {
                return None;
            };
            is_cgp_definition_impl(tcx, impl_did.to_def_id()).then(|| contexts_of(&imp))
        })
    }
}

/// The type parameters of `imp`, the one that is its context apart.
fn contexts_of(imp: &Impl<'_>) -> DefinitionContexts {
    let own = context_param(imp);
    let params = imp.generics.params.iter();
    let others = params
        .filter(|param| matches!(param.kind, GenericParamKind::Type { .. }))
        .map(|param| param.name.ident().to_string())
        .filter(|param| own.as_ref() != Some(param))
        .collect();
    DefinitionContexts { own, others }
}

/// The type parameter that is the context of `imp`: the type that a blanket impl is for, or else
/// the first type argument of the provider trait. `None` when that argument is a concrete type.
fn context_param(imp: &Impl<'_>) -> Option<String> {
    let of_provider_trait = || {
        let path = imp.of_trait?.trait_ref.path;
        let mut args = path.segments.last()?.args().args.iter();
        // A later parameter is one of the component's own, beside a concrete context.
        let context = args.find_map(|arg| match arg {
            GenericArg::Type(ty) => Some(ty.as_unambig_ty()),
            _ => None,
        })?;
        param_name(context)
    };
    param_name(imp.self_ty).or_else(of_provider_trait)
}

/// The name of the type parameter that `ty` is.
fn param_name(ty: &Ty<'_>) -> Option<String> {
    match ty.kind {
        TyKind::Path(QPath::Resolved(None, path))
            if matches!(path.res, Res::Def(DefKind::TyParam, _)) =>
        {
            Some(path.segments.last()?.ident.to_string())
        }
        _ => None,
    }
}
