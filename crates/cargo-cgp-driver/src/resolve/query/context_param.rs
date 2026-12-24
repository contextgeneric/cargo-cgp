//! Reading the reserved `__Context__` parameter the CGP macros give their generated impls.

use cargo_cgp_facts::{
    ContextParamFinder, ContextParamFinderComponent, HasDefIdType, HasSpanType,
    MacroImplRecognizer, MacroImplRecognizerComponent,
};
use cargo_cgp_item_names::{
    CGP_BUILDER_MACRO, CGP_FN_MACRO, CGP_IMPL_CONTEXT_PARAM, CGP_IMPL_MACRO, CGP_MODULE_MACRO,
};
use cargo_cgp_macro_names::invokes_macro;
use cgp::prelude::*;
use rustc_hir::{GenericParamKind, ItemKind, ParamName};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::{DefId, LocalDefId};
use rustc_span::hygiene::{ExpnKind, MacroKind};

use crate::resolve::query::HasTcx;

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
/// the spans its program wrote.
pub fn is_cgp_definition_impl(tcx: TyCtxt<'_>, impl_did: DefId) -> bool {
    let Some(local) = impl_did.as_local() else {
        return false;
    };
    let item = tcx.hir_expect_item(local);
    let ItemKind::Impl(imp) = item.kind else {
        return false;
    };
    let from_macro = |span: Span, name: &str| {
        span.macro_backtrace().any(|expansion| {
            matches!(expansion.kind, ExpnKind::Macro(MacroKind::Attr, macro_name)
                if invokes_macro(macro_name.as_str(), name))
        })
    };
    from_macro(item.span, CGP_FN_MACRO)
        || from_macro(item.span, CGP_MODULE_MACRO)
        || imp
            .of_trait
            .is_some_and(|header| from_macro(header.trait_ref.path.span, CGP_IMPL_MACRO))
}

/// Whether `impl_did` is the blanket impl a `#[cgp_builder]` lowered a composite into. The macro
/// writes the whole item, as `#[cgp_fn]` does. A hand-written impl of the same shape keeps the
/// spans of its own source.
pub fn is_cgp_builder_impl(tcx: TyCtxt<'_>, impl_did: DefId) -> bool {
    let Some(local) = impl_did.as_local() else {
        return false;
    };
    let item = tcx.hir_expect_item(local);
    matches!(item.kind, ItemKind::Impl(_))
        && item.span.macro_backtrace().any(|expansion| {
            matches!(expansion.kind, ExpnKind::Macro(MacroKind::Attr, macro_name)
                if invokes_macro(macro_name.as_str(), CGP_BUILDER_MACRO))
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
