//! Reading the reserved `__Context__` parameter the CGP macros give their generated impls.

use cargo_cgp_facts::{
    ContextParamFinder, ContextParamFinderComponent, HasDefIdType, HasSpanType,
    MacroImplRecognizer, MacroImplRecognizerComponent,
};
use cargo_cgp_item_names::{
    CGP_AUTO_DISPATCH_MACRO, CGP_BUILDER_MACRO, CGP_FN_MACRO, CGP_IMPL_CONTEXT_PARAM,
    CGP_IMPL_MACRO, CGP_MODULE_MACRO,
};
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_hir::{GenericParamKind, ItemKind, ParamName};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::{DefId, LocalDefId};

use crate::is_from_macro_of_cgp;

/// Whether the impl declares a type parameter named `__Context__`, the reserved context the CGP
/// macros give their generated impls. Read from the HIR, so no query on the impl is forced.
pub fn has_context_param(tcx: TyCtxt<'_>, impl_did: LocalDefId) -> bool {
    context_param_span(tcx, impl_did).is_some()
}

/// The span of the impl's `__Context__` type parameter, the macro call site every token a CGP macro
/// synthesizes shares, or `None` when the impl declares no such parameter.
pub fn context_param_span(tcx: TyCtxt<'_>, impl_did: LocalDefId) -> Option<Span> {
    let ItemKind::Impl(imp) = tcx.hir_expect_item(impl_did).kind else {
        return None;
    };
    imp.generics.params.iter().find_map(|param| {
        (matches!(param.kind, GenericParamKind::Type { .. })
            && matches!(param.name, ParamName::Plain(ident) if ident.name.as_str() == CGP_IMPL_CONTEXT_PARAM))
        .then_some(param.span)
    })
}

/// Whether `impl_did` is the impl a `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]` lowered a
/// definition into, the definitions that take `#[uses]`. `#[cgp_impl]` writes the impl's trait
/// path, in its explicit-context form too, which names its context itself, and `#[cgp_fn]` and
/// `#[cgp_module]` the whole item; a hand-written impl, with or without `#[cgp_provider]`, keeps
/// the spans its program wrote. Each macro is known by its own definition, whatever name the
/// program imports it by.
///
/// Precondition: name resolution is over, as [`is_from_macro_of_cgp`] needs.
pub fn is_cgp_definition_impl(tcx: TyCtxt<'_>, impl_did: DefId) -> bool {
    let Some(local) = impl_did.as_local() else {
        return false;
    };
    let item = tcx.hir_expect_item(local);
    let ItemKind::Impl(imp) = item.kind else {
        return false;
    };
    let writes_item = |name: &str| [CGP_FN_MACRO, CGP_MODULE_MACRO].contains(&name);
    is_from_macro_of_cgp(tcx, item.span, writes_item)
        || imp.of_trait.is_some_and(|header| {
            let path = header.trait_ref.path.span;
            is_from_macro_of_cgp(tcx, path, |name| name == CGP_IMPL_MACRO)
        })
}

/// Whether `impl_did` is the blanket impl a `#[cgp_builder]` lowered a composite into. The macro
/// writes the whole item, as `#[cgp_fn]` does. A hand-written impl of the same shape keeps the
/// spans of its own source. The macro is known by its own definition.
///
/// Precondition: name resolution is over, as [`is_from_macro_of_cgp`] needs.
pub fn is_cgp_builder_impl(tcx: TyCtxt<'_>, impl_did: DefId) -> bool {
    let Some(local) = impl_did.as_local() else {
        return false;
    };
    let item = tcx.hir_expect_item(local);
    matches!(item.kind, ItemKind::Impl(_))
        && is_from_macro_of_cgp(tcx, item.span, |name| name == CGP_BUILDER_MACRO)
}

/// Whether `impl_did` is an impl that `#[cgp_auto_dispatch]` wrote: the blanket impl of its trait,
/// or one of the hidden traits that take an enum apart. The macro spans the blanket impl on the
/// trait's name, a token of the program, so the type of the impl tells whose it is. The macro is
/// known by its own definition.
///
/// Precondition: name resolution is over, as [`is_from_macro_of_cgp`] needs.
pub fn is_cgp_auto_dispatch_impl(tcx: TyCtxt<'_>, impl_did: DefId) -> bool {
    let Some(local) = impl_did.as_local() else {
        return false;
    };
    let ItemKind::Impl(imp) = tcx.hir_expect_item(local).kind else {
        return false;
    };
    is_from_macro_of_cgp(tcx, imp.self_ty.span, |name| {
        name == CGP_AUTO_DISPATCH_MACRO
    })
}

/// Recognizes an impl by the macros that its tokens come from, as [`is_cgp_definition_impl`] does.
#[cgp_impl(new RecognizeByExpansion)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> MacroImplRecognizer {
    fn is_definition_impl(&self, impl_did: DefId) -> bool {
        is_cgp_definition_impl(self.tcx(), impl_did)
    }
}

/// Reads the parameter off a local impl's source, as [`context_param_span`] does.
#[cgp_impl(new ReadContextParam)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span})]
impl<'tcx> ContextParamFinder {
    fn context_param_span(&self, impl_did: DefId) -> Option<Span> {
        context_param_span(self.tcx(), impl_did.as_local()?)
    }
}
