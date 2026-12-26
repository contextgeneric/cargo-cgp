//! Reading from the compiler what the decisions on an undeclared requirement, an unimported
//! abstract type, and a misspelled import ask.
//!
//! The error on an unimported type arrives while the compiler lowers the definition's types, so the
//! readers that its decision asks read the HIR and trait definitions alone.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{HasDefIdType, HasObligationType, HasSpanType, HasTyType};
use cargo_cgp_rustc_handle::{HasTcx, byte_range};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_macro_impls::context_param_span;
use cargo_cgp_rustc_method_traits::trait_items_named;
use cargo_cgp_undeclared_requirements::{
    AssociatedItemLister, AssociatedItemListerComponent, BlanketImplLister,
    BlanketImplListerComponent, ContextBoundPrinter, ContextBoundPrinterComponent,
    ContextParamImpl, ContextParamImplLister, ContextParamImplListerComponent, HasDefinitionTypes,
    MethodOwner, MethodOwnerLister, MethodOwnerListerComponent, PrecedingTextReader,
    PrecedingTextReaderComponent, TraitRequirement, TraitRequirementLister,
    TraitRequirementListerComponent, TraitSearcher, TraitSearcherComponent,
};
use cgp::prelude::*;
use rustc_hir::def::DefKind;
use rustc_hir::{ImplItemKind, ItemKind};
use rustc_middle::ty::print::{PrintTraitRefExt as _, with_forced_trimmed_paths};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeFoldable as _};
use rustc_span::def_id::{DefId, LocalDefId};
use rustc_span::{Span, Symbol, kw};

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

/// Prints the bound's trait under `with_forced_trimmed_paths!`, with `Self` in place of the
/// context, the name that a provider's `#[uses(…)]` gives it.
#[cgp_impl(new PrintBoundOnSelf)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
)]
impl<'tcx> ContextBoundPrinter {
    fn print_context_bound(&self, obligation: Obligation, context: Ty) -> String {
        let bound = context_as_self(self.tcx(), obligation.skip_binder().trait_ref, context);
        with_forced_trimmed_paths!(bound.print_only_trait_path().to_string())
    }
}

/// Reads the methods of the crate from the HIR.
#[cgp_impl(new ReadMethodsAround)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasDefinitionTypes.{open MethodOwner},
)]
impl<'tcx> MethodOwnerLister {
    fn method_owners_at(&self, caret: Span) -> Vec<MethodOwner> {
        let tcx = self.tcx();
        let items = tcx.hir_crate_items(());
        let methods = items
            .trait_items()
            .map(|id| id.owner_id.def_id)
            .chain(items.impl_items().map(|id| id.owner_id.def_id));
        methods
            .filter(|&method| {
                tcx.def_kind(method) == DefKind::AssocFn
                    && tcx
                        .hir_span_with_body(tcx.local_def_id_to_hir_id(method))
                        .contains(caret)
            })
            .filter_map(|method| {
                let parent = tcx.local_parent(method);
                match tcx.def_kind(parent) {
                    DefKind::Impl { .. } => Some(MethodOwner::Impl(parent.to_def_id())),
                    DefKind::Trait => Some(MethodOwner::Trait(parent.to_def_id())),
                    _ => None,
                }
            })
            .collect()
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
#[cgp_impl(new ReadAssociatedItems)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> AssociatedItemLister {
    fn associated_items(&self, trait_did: DefId) -> Vec<DefId> {
        let items = self.tcx().associated_items(trait_did);
        items
            .in_definition_order()
            .map(|item| item.def_id)
            .collect()
    }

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
    fn traits_named(&self, name: &str) -> Vec<DefId> {
        let tcx = self.tcx();
        tcx.all_traits_including_private()
            .filter(|&trait_did| tcx.item_name(trait_did).as_str() == name)
            .collect()
    }

    fn traits_with_type(&self, name: &str) -> Vec<DefId> {
        trait_items_named(self.tcx(), Symbol::intern(name), |item| {
            item.kind.tag() == ty::AssocTag::Type
        })
        .map(|(trait_did, _)| trait_did)
        .collect()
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

/// `bound` with the generated context written as `Self`, so a requirement such as
/// `CanCompareWith<__Context__>` reads `CanCompareWith<Self>`.
fn context_as_self<'tcx>(
    tcx: TyCtxt<'tcx>,
    bound: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
) -> ty::TraitRef<'tcx> {
    let self_ty = Ty::new_param(tcx, 0, kw::SelfUpper);
    bound.fold_with(&mut ty::BottomUpFolder {
        tcx,
        ty_op: |ty| if ty == context { self_ty } else { ty },
        lt_op: |region| region,
        ct_op: |ct| ct,
    })
}
