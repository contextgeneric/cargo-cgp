//! Reading from the compiler which alias a path names.

use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_item_names::CGP_IMPL_CONTEXT_PARAM;
use cargo_cgp_module_types::{AliasUse, AliasUseFinder, AliasUseFinderComponent, HasAliasUseType};
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_handle::{HasTcx, same_range};
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::intravisit::{self, Visitor};
use rustc_hir::{GenericArg, HirId, ItemKind, Path, QPath, Ty, TyKind};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::{DefId, LocalDefId};
use rustc_span::hygiene::{ExpnData, ExpnKind, MacroKind};
use rustc_span::symbol::kw;

/// Finds the path in the HIR, and reads what is around it there too.
#[cgp_impl(new ReadAliasPaths)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasAliasUseType.{open AliasUse},
)]
impl<'tcx> AliasUseFinder {
    fn alias_use_at(&self, caret: Span) -> Option<AliasUse> {
        let tcx = self.tcx();
        let (alias, path, name, written) = tcx.hir_body_owners().find_map(|owner| {
            let mut search = AliasSearch { caret, found: None };
            search.visit_expr(tcx.hir_body_owned_by(owner).value);
            search.found
        })?;
        let owner = tcx.hir_enclosing_body_owner(path).to_def_id();
        let function = tcx.typeck_root_def_id(owner).expect_local();
        let impl_did = tcx
            .opt_local_parent(function)
            .filter(|&parent| matches!(tcx.def_kind(parent), DefKind::Impl { .. }));
        Some(AliasUse {
            alias,
            written,
            impl_did: impl_did
                .map(LocalDefId::to_def_id)
                .filter(|&parent| tcx.def_kind(parent) == DefKind::Impl { of_trait: true }),
            contexts_around: contexts_around(tcx, tcx.opt_parent(alias)?, function, impl_did),
            macro_call: macro_call_around(tcx, function, name),
        })
    }
}

/// Looks for a path that names an alias at a place.
struct AliasSearch {
    caret: Span,
    /// The alias, the path that names it, the place of the name, and the path as written.
    found: Option<(DefId, HirId, Span, String)>,
}

impl<'tcx> Visitor<'tcx> for AliasSearch {
    fn visit_path(&mut self, path: &Path<'tcx>, id: HirId) {
        if let (Res::Def(DefKind::TyAlias, alias), Some(name)) = (path.res, path.segments.last())
            && name.args.is_none()
            // The caret is on the name for a plain name, and on the whole path for one with several
            // parts. It is on the path in a macro's text for a name that the macro takes.
            && (same_range(name.ident.span, self.caret) || same_range(path.span, self.caret))
        {
            self.found
                .get_or_insert_with(|| (alias, id, name.ident.span, written_path(path)));
        }
        intravisit::walk_path(self, path);
    }
}

/// `path` as the program writes it, without its arguments.
fn written_path(path: &Path<'_>) -> String {
    let names = path
        .segments
        .iter()
        .map(|segment| match segment.ident.name {
            // A path from the root begins with a part that the program does not write.
            kw::PathRoot => String::new(),
            name => name.to_string(),
        });
    names.collect::<Vec<_>>().join("::")
}

/// The first type argument of each alias of `module` that the header of `impl_did` and the
/// signature or the type of `function` name.
fn contexts_around(
    tcx: TyCtxt<'_>,
    module: DefId,
    function: LocalDefId,
    impl_did: Option<LocalDefId>,
) -> Vec<String> {
    let mut collector = ContextCollector {
        tcx,
        module,
        contexts: Vec::new(),
    };
    if let Some(ItemKind::Impl(imp)) = impl_did.map(|local| tcx.hir_expect_item(local).kind) {
        collector.visit_generics(imp.generics);
        if let Some(header) = imp.of_trait {
            collector.visit_trait_ref(&header.trait_ref);
        }
        collector.visit_ty_unambig(imp.self_ty);
    }
    let node = tcx.hir_node_by_def_id(function);
    if let Some(generics) = node.generics() {
        collector.visit_generics(generics);
    }
    if let Some(decl) = node.fn_decl() {
        collector.visit_fn_decl(decl);
    }
    // The type of a constant or a static.
    if let Some(ty) = node.ty() {
        collector.visit_ty_unambig(ty);
    }
    collector.contexts
}

/// Collects the contexts that types give the aliases of a module.
struct ContextCollector<'tcx> {
    tcx: TyCtxt<'tcx>,
    module: DefId,
    contexts: Vec<String>,
}

impl<'tcx> Visitor<'tcx> for ContextCollector<'tcx> {
    fn visit_path(&mut self, path: &Path<'tcx>, _id: HirId) {
        if let (Res::Def(DefKind::TyAlias, alias), Some(name)) = (path.res, path.segments.last())
            && self.tcx.opt_parent(alias) == Some(self.module)
            && let Some(context) = name
                .args()
                .args
                .iter()
                .find_map(|arg| match arg {
                    GenericArg::Type(ty) => Some(ty.as_unambig_ty()),
                    _ => None,
                })
                .and_then(|ty| written_context(self.tcx, ty))
            && !self.contexts.contains(&context)
        {
            self.contexts.push(context);
        }
        intravisit::walk_path(self, path);
    }
}

/// The context `ty` as the program writes it.
fn written_context(tcx: TyCtxt<'_>, ty: &Ty<'_>) -> Option<String> {
    if let TyKind::Path(QPath::Resolved(None, path)) = ty.kind {
        match path.res {
            Res::SelfTyAlias { .. } | Res::SelfTyParam { .. } => return Some("Self".to_owned()),
            Res::Def(DefKind::TyParam, param)
                if tcx.item_name(param).as_str() == CGP_IMPL_CONTEXT_PARAM =>
            {
                return Some("Self".to_owned());
            }
            _ => {}
        }
    }
    tcx.sess.source_map().span_to_snippet(ty.span).ok()
}

/// The name of the innermost function-like macro whose call holds `place`, or whose own text does.
/// Only a call in the body of `function` counts, and not one that writes the whole function.
fn macro_call_around(tcx: TyCtxt<'_>, function: LocalDefId, place: Span) -> Option<String> {
    let body = tcx.hir_body_owned_by(function).value.span;
    let calls = local_body_exprs(tcx)
        .flat_map(|expr| expr.span.macro_backtrace())
        .filter(|call| call.call_site.contains(place))
        .chain(place.macro_backtrace())
        .filter(|call| body.contains(call.call_site));
    let of_function = calls.filter_map(|call| Some((function_like(&call)?, call.call_site)));
    let innermost = of_function.min_by_key(|(_, site)| site.hi() - site.lo());
    innermost.map(|(name, _)| name)
}

/// The name of the macro of `call`, without its path, when the call is one with a `!`.
fn function_like(call: &ExpnData) -> Option<String> {
    match call.kind {
        ExpnKind::Macro(MacroKind::Bang, name) => {
            name.as_str().rsplit("::").next().map(str::to_owned)
        }
        _ => None,
    }
}
