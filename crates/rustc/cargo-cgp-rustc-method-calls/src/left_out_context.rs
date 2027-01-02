//! Whether a method call leaves out the context that a provider's function takes.

use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_components::is_provider_trait;
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_hir::ExprKind;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// Comparing a method call with the function of a provider trait that has the method's name.
#[cgp_component(LeftOutContextFinder)]
pub trait CanFindLeftOutContext {
    /// Whether the function declared at `function` is one of a provider trait, and each method call
    /// whose method's name is at `caret` gives fewer arguments than it takes. The function takes
    /// the context where the method takes its receiver. So a call that was written for the method
    /// leaves the context out, and one on a provider gives it: `text.greet()` beside
    /// `GreetHello.greet(&app)`.
    ///
    /// `trait_path` is the trait's path as rustc prints it. It tells the provider trait from the
    /// consumer trait, whose method has the same place.
    ///
    /// Postcondition: `false` when no method's name is at `caret`, when the trait is not a provider
    /// trait, and for a function without a context, as of a method without a receiver.
    fn leaves_out_context(&self, caret: Span, trait_path: &str, function: Span) -> bool;
}

/// Counts the arguments of the calls, and the parameters of the function.
#[cgp_impl(new CountArguments)]
#[uses(HasTcx<'tcx>)]
impl<'tcx> LeftOutContextFinder {
    fn leaves_out_context(&self, caret: Span, trait_path: &str, function: Span) -> bool {
        let tcx = self.tcx();
        let Some(function_did) = provider_function_at(tcx, trait_path, function) else {
            return false;
        };
        let taken = tcx.fn_arg_idents(function_did).len();
        let mut given = local_body_exprs(tcx)
            .filter_map(|expr| match expr.kind {
                ExprKind::MethodCall(segment, _, args, _) if segment.ident.span == caret => {
                    Some(args.len())
                }
                _ => None,
            })
            .peekable();
        given.peek().is_some() && given.all(|args| args < taken)
    }
}

/// The function declared at `place` of a provider trait whose path is `trait_path`.
fn provider_function_at(tcx: TyCtxt<'_>, trait_path: &str, place: Span) -> Option<DefId> {
    let name = trait_path.rsplit("::").next()?;
    tcx.all_traits_including_private()
        .filter(|&trait_did| tcx.item_name(trait_did).as_str() == name)
        .filter(|&trait_did| is_provider_trait(tcx, trait_did))
        .find_map(|trait_did| {
            tcx.associated_items(trait_did)
                .in_definition_order()
                .filter(|item| matches!(item.kind, ty::AssocKind::Fn { .. }))
                .map(|item| item.def_id)
                .find(|&function_did| tcx.def_span(function_did) == place)
        })
}
