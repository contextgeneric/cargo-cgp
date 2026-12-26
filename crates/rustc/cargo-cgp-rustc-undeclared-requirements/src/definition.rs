//! Reading from the compiler what the decisions on an undeclared requirement, an unimported
//! abstract type, and a misspelled import ask.
//!
//! The error on an unimported type arrives while the compiler lowers the definition's types, so the
//! readers that its decision asks read the HIR and trait definitions alone.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use std::ops::ControlFlow;

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{HasDefIdType, HasObligationType, HasSpanType, HasTyType};
use cargo_cgp_rustc_handle::{HasTcx, byte_range, same_range, trait_path_named};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_macro_impls::context_param_span;
use cargo_cgp_rustc_method_traits::trait_items_named;
use cargo_cgp_undeclared_requirements::{
    AssociatedTypeLister, AssociatedTypeListerComponent, BareTypeLister, BareTypeListerComponent,
    BlanketImplLister, BlanketImplListerComponent, ContextBoundPrinter,
    ContextBoundPrinterComponent, ContextParamImpl, ContextParamImplLister,
    ContextParamImplListerComponent, ErrorBound, ErrorBoundPrinter, ErrorBoundPrinterComponent,
    HasDefinitionTypes, ItemAround, ItemsAroundLister, ItemsAroundListerComponent, PathTraitReader,
    PathTraitReaderComponent, PrecedingTextReader, PrecedingTextReaderComponent, TraitRequirement,
    TraitRequirementLister, TraitRequirementListerComponent, TraitSearcher, TraitSearcherComponent,
};
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Namespace, Res};
use rustc_hir::intravisit::{self, Visitor};
use rustc_hir::{
    self as hir, AmbigArg, HirId, Impl, ImplItemKind, ItemKind, Path, PathSegment, QPath, TyKind,
};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::hir::nested_filter;
use rustc_middle::ty::elaborate::elaborate;
use rustc_middle::ty::print::{FmtPrinter, Print, PrintPolyTraitClauseExt as _};
use rustc_middle::ty::{
    self, Ty, TyCtxt, TypeVisitableExt as _, TypingMode, Unnormalized, Upcast as _,
};
use rustc_span::def_id::{DefId, LocalDefId};
use rustc_span::{Span, Symbol};
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use crate::declared_bound::{as_declared, every_lifetime};

/// Reads the impls and their places from the HIR.
#[cgp_impl(new ReadImplsWithContextParam)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasDefinitionTypes.{open ContextParamImpl})]
impl<'tcx> ContextParamImplLister {
    fn context_param_impls(&self) -> Vec<ContextParamImpl> {
        let tcx = self.tcx();
        local_trait_impls(tcx)
            .filter_map(|local| {
                let context_param = context_param_span(tcx, local)?;
                Some(ContextParamImpl {
                    impl_did: local.to_def_id(),
                    range: byte_range(tcx.hir_expect_item(local).span),
                    context_param: byte_range(context_param),
                    method_bodies: method_bodies(tcx, local),
                })
            })
            .collect()
    }
}

/// Reads the trait clauses of the impl's trait, for the arguments that the impl gives it.
#[cgp_impl(new ReadTraitClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasDefinitionTypes.{open TraitRequirement},
)]
impl<'tcx> TraitRequirementLister {
    fn trait_requirements(&self, impl_did: DefId) -> Vec<TraitRequirement> {
        let tcx = self.tcx();
        let trait_ref = tcx
            .impl_trait_ref(impl_did)
            .instantiate_identity()
            .skip_norm_wip();
        tcx.clauses_of(trait_ref.def_id)
            .instantiate_own(tcx, trait_ref.args)
            .filter_map(|(clause, _)| clause.skip_norm_wip().as_trait_clause())
            .map(|obligation| {
                let bound = obligation.skip_binder().trait_ref;
                TraitRequirement {
                    obligation,
                    trait_did: bound.def_id,
                    bounded: bound.self_ty(),
                }
            })
            .collect()
    }
}

/// Writes the bound as [`trait_path_named`] does, with `Self` in place of the context, the name
/// that a provider's `#[uses(…)]` gives it, and with the lifetimes that this function leaves out.
#[cgp_impl(new PrintBoundOnSelf)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> ContextBoundPrinter {
    fn print_context_bound(
        &self,
        obligation: Obligation,
        context: Ty,
        name: Option<&str>,
    ) -> String {
        let tcx = self.tcx();
        let bound = as_declared(tcx, obligation.skip_binder().trait_ref, context);
        let every_lifetime = every_lifetime(tcx, obligation.bound_vars());
        format!("{every_lifetime}{}", trait_path_named(bound, name))
    }
}

/// Writes each bound as the compiler's own reports of an unmet bound do.
#[cgp_impl(new PrintBoundsAsErrors)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> ErrorBoundPrinter {
    fn error_bounds(&self, obligation: Obligation, definition: DefId) -> Vec<ErrorBound> {
        let tcx = self.tcx();
        let on_type = obligation.skip_binder().self_ty();
        let held = elaborate(tcx, [obligation.upcast(tcx)])
            .filter_map(|clause: ty::Clause<'tcx>| clause.as_trait_clause())
            .filter(|bound| bound.skip_binder().self_ty() == on_type);
        let mut written = Vec::new();
        for bound in held {
            let forms = [Some(bound), settled_under(tcx, bound, definition)];
            for bound in forms.into_iter().flatten() {
                let bound = ErrorBound {
                    bound: text_in_error(tcx, bound.print_with_bound_constness(None)),
                    trait_path: text_in_error(tcx, bound.print_modifiers_and_trait_path()),
                    types: types_given_by(tcx, bound),
                };
                if !written.contains(&bound) {
                    written.push(bound);
                }
            }
        }
        written
    }
}

/// Reads the traits and impls of the crate from the HIR.
#[cgp_impl(new ReadItemsAround)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasDefinitionTypes.{open ItemAround},
)]
impl<'tcx> ItemsAroundLister {
    fn items_around(&self, caret: Span) -> Vec<ItemAround> {
        let tcx = self.tcx();
        let mut traits = Vec::new();
        let mut impls = Vec::new();
        for id in tcx.hir_crate_items(()).free_items() {
            let item = id.owner_id.to_def_id();
            match tcx.hir_item(id).kind {
                ItemKind::Trait { items, .. } => {
                    if items
                        .iter()
                        .any(|item| holds(tcx, item.owner_id.def_id, caret))
                    {
                        traits.push((item, ItemAround::Trait(item)));
                    }
                }
                ItemKind::Impl(ref imp) => {
                    let mut members = imp.items.iter();
                    if members.any(|item| holds(tcx, item.owner_id.def_id, caret))
                        || is_in_header(imp, caret)
                    {
                        impls.push((item, ItemAround::Impl(item)));
                    }
                }
                _ => {}
            }
        }
        traits.append(&mut impls);
        let holds_another = |outer: DefId| {
            let mut others = traits.iter();
            others.any(|&(inner, _)| inner != outer && tcx.is_descendant_of(inner, outer))
        };
        let innermost = traits.iter().filter(|&&(item, _)| !holds_another(item));
        innermost.map(|&(_, item)| item).collect()
    }
}

/// Reads the impls that the compiler files under no type.
#[cgp_impl(new ReadBlanketImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> BlanketImplLister {
    fn blanket_impls(&self, trait_did: DefId) -> Vec<DefId> {
        self.tcx()
            .trait_impls_of(trait_did)
            .blanket_impls()
            .to_vec()
    }
}

/// Reads the items that the compiler holds for the trait.
#[cgp_impl(new ReadAssociatedTypes)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> AssociatedTypeLister {
    fn associated_types(&self, trait_did: DefId) -> Vec<String> {
        let items = self.tcx().associated_items(trait_did);
        items
            .in_definition_order()
            .filter(|item| item.kind.tag() == ty::AssocTag::Type)
            // A method that returns an `impl Trait` gives the trait a type without a name.
            .filter_map(|item| item.opt_name())
            .map(|name| name.to_string())
            .collect()
    }
}

/// Searches every trait of the program and its dependencies.
#[cgp_impl(new SearchTraits)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> TraitSearcher {
    fn traits_with_type(&self, name: &str) -> Vec<DefId> {
        trait_items_named(self.tcx(), Symbol::intern(name), |item| {
            item.kind.tag() == ty::AssocTag::Type
        })
        .map(|(trait_did, _)| trait_did)
        .collect()
    }
}

/// Reads the paths of the crate from the HIR, where name resolution keeps what each name stands
/// for, also in a path whose last one it did not find.
#[cgp_impl(new ReadResolvedPaths)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span})]
impl<'tcx> PathTraitReader {
    fn trait_of_path(&self, caret: Span) -> Option<DefId> {
        trait_of_path(self.tcx(), caret)
    }
}

/// Reads the item from the HIR, where a path that name resolution did not find keeps its names.
#[cgp_impl(new ReadUnresolvedTypes)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> BareTypeLister {
    fn bare_types(&self, item: DefId, name: &str) -> Vec<ByteRange> {
        bare_types(self.tcx(), item.expect_local(), Symbol::intern(name))
    }
}

/// Reads the text from the compiler's source map.
#[cgp_impl(new ReadSourceBefore)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasSpanType.{Span = Span})]
impl<'tcx> PrecedingTextReader {
    fn text_before(&self, span: Span) -> Option<String> {
        let source_map = self.tcx().sess.source_map();
        source_map.span_to_prev_source(span).ok()
    }
}

/// The associated types of the trait of `bound` on its type, as an error writes a type. One with
/// parameters of its own is left out, and a bound over every lifetime gives none.
fn types_given_by<'tcx>(tcx: TyCtxt<'tcx>, bound: ty::PolyTraitClause<'tcx>) -> Vec<String> {
    let Some(bound) = bound.no_bound_vars() else {
        return Vec::new();
    };
    let items = tcx.associated_items(bound.def_id());
    items
        .in_definition_order()
        .filter(|item| item.is_type() && item.opt_name().is_some())
        .filter(|item| tcx.generics_of(item.def_id).own_params.is_empty())
        .map(|item| {
            let args = bound.trait_ref.args;
            Ty::new_projection(tcx, ty::IsRigid::No, item.def_id, args).to_string()
        })
        .collect()
}

/// `bound` with the type that each associated type in it stands for under the declarations of
/// `definition`, or `None` when one of them stays open.
fn settled_under<'tcx>(
    tcx: TyCtxt<'tcx>,
    bound: ty::PolyTraitClause<'tcx>,
    definition: DefId,
) -> Option<ty::PolyTraitClause<'tcx>> {
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let env = tcx.param_env(definition);
    let settled = ocx.normalize(&ObligationCause::dummy(), env, Unnormalized::new_wip(bound));
    let is_settled = ocx.evaluate_obligations_error_on_ambiguity().no_errors();
    let settled = infcx.deeply_resolve_ignoring_regions(settled);
    // A variable means nothing outside of this inference context.
    (is_settled && !settled.has_infer()).then_some(settled)
}

/// `value` as an error of the compiler writes it, shortened when it is too long for the width of
/// the output, as `TyCtxt::short_string` does. That function also writes each shortened text to a
/// file, which only the error itself should.
fn text_in_error<'tcx, T>(tcx: TyCtxt<'tcx>, value: T) -> String
where
    T: Copy + for<'a> Print<FmtPrinter<'a, 'tcx>>,
{
    let width = tcx.sess.diagnostic_width();
    let whole = tcx.string_with_limit(value, usize::MAX, Namespace::TypeNS);
    let options = &tcx.sess.opts;
    let is_shortened = options.unstable_opts.write_long_types_to_disk && !options.verbose;
    if whole.len() <= width * 2 / 3 || !is_shortened {
        return whole;
    }
    tcx.string_with_limit(value, width / 2, Namespace::TypeNS)
}

/// The trait before the name at `caret` in the first path of the crate that goes through one.
fn trait_of_path(tcx: TyCtxt<'_>, caret: Span) -> Option<DefId> {
    struct FindPath<'tcx> {
        tcx: TyCtxt<'tcx>,
        caret: Span,
    }
    impl<'tcx> Visitor<'tcx> for FindPath<'tcx> {
        type NestedFilter = nested_filter::OnlyBodies;
        type Result = ControlFlow<DefId>;

        fn maybe_tcx(&mut self) -> TyCtxt<'tcx> {
            self.tcx
        }

        fn visit_path(&mut self, path: &Path<'tcx>, _id: HirId) -> Self::Result {
            if let [.., owner, name] = path.segments
                && same_range(name.ident.span, self.caret)
                && let Res::Def(DefKind::Trait, trait_did) = owner.res
            {
                return ControlFlow::Break(trait_did);
            }
            intravisit::walk_path(self, path)
        }
    }
    let mut find = FindPath { tcx, caret };
    tcx.hir_visit_all_item_likes_in_crate(&mut find)
        .break_value()
}

/// The places of the type `name` in the trait or impl `item`, by itself, without arguments, and not
/// found by name resolution.
fn bare_types(tcx: TyCtxt<'_>, item: LocalDefId, name: Symbol) -> Vec<ByteRange> {
    struct ListTypes<'tcx> {
        tcx: TyCtxt<'tcx>,
        name: Symbol,
        found: Vec<ByteRange>,
    }
    impl<'tcx> Visitor<'tcx> for ListTypes<'tcx> {
        type NestedFilter = nested_filter::OnlyBodies;

        fn maybe_tcx(&mut self) -> TyCtxt<'tcx> {
            self.tcx
        }

        fn visit_ty(&mut self, ty: &'tcx hir::Ty<'tcx, AmbigArg>) {
            if let TyKind::Path(QPath::Resolved(None, path)) = ty.kind
                && let [segment] = path.segments
                && path.res == Res::Err
                && segment.args.is_none()
                && segment.ident.name == self.name
            {
                self.found.push(byte_range(segment.ident.span));
            }
            intravisit::walk_ty(self, ty);
        }
    }
    let mut list = ListTypes {
        tcx,
        name,
        found: Vec::new(),
    };
    let whole = tcx.hir_expect_item(item);
    list.visit_item(whole);
    match whole.kind {
        ItemKind::Trait { items, .. } => {
            for &member in items {
                list.visit_trait_item(tcx.hir_trait_item(member));
            }
        }
        ItemKind::Impl(imp) => {
            for &member in imp.items {
                list.visit_impl_item(tcx.hir_impl_item(member));
            }
        }
        _ => {}
    }
    list.found
}

/// Whether the item `member` of a trait or an impl holds `caret`, in its signature or its body.
fn holds(tcx: TyCtxt<'_>, member: LocalDefId, caret: Span) -> bool {
    let whole = tcx.hir_span_with_body(tcx.local_def_id_to_hir_id(member));
    whole.contains(caret)
}

/// Whether a name at `caret` stands in the trait that `imp` names, or in a bound of the impl: one
/// in its `where` clause, one beside a parameter, or one that an attribute gives it.
///
/// The name's own place decides. A macro that rewrites `Self` gives the word another place, and the
/// place of the whole path `Self::Error` then says nothing.
fn is_in_header<'tcx>(imp: &'tcx Impl<'tcx>, caret: Span) -> bool {
    struct FindName {
        caret: Span,
    }
    impl<'tcx> Visitor<'tcx> for FindName {
        type Result = ControlFlow<()>;

        fn visit_path_segment(&mut self, segment: &'tcx PathSegment<'tcx>) -> Self::Result {
            if segment.ident.span.contains(self.caret) {
                return ControlFlow::Break(());
            }
            intravisit::walk_path_segment(self, segment)
        }
    }
    let mut find = FindName { caret };
    let in_trait = imp
        .of_trait
        .is_some_and(|of_trait| find.visit_trait_ref(&of_trait.trait_ref).is_break());
    in_trait || find.visit_generics(imp.generics).is_break()
}

/// The bytes of the body of each of the impl's methods.
fn method_bodies(tcx: TyCtxt<'_>, impl_did: LocalDefId) -> Vec<ByteRange> {
    let ItemKind::Impl(imp) = tcx.hir_expect_item(impl_did).kind else {
        return Vec::new();
    };
    imp.items
        .iter()
        .filter_map(|&item_id| match tcx.hir_impl_item(item_id).kind {
            ImplItemKind::Fn(_, body) => Some(byte_range(tcx.hir_body(body).value.span)),
            _ => None,
        })
        .collect()
}
