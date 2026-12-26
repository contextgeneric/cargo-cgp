//! Reading from the compiler what the decisions on a misused trait ask.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/trait-misuse.md`.

use cargo_cgp_facts::{
    HasDefIdType, HasSpanType, HasTyType, MisusedDependencyRecognizer,
    MisusedDependencyRecognizerComponent,
};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, CGP_IMPL_CONTEXT_PARAM, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes, find_cgp_trait, same_range};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_macro_impls::context_param_span;
use cargo_cgp_trait_misuse::{
    ArgumentKind, BoundedType, ContextImpl, ContextImplLister, ContextImplListerComponent,
    HasWrittenImplTypes, ImplForType, MissingMarkerRecognizer, MissingMarkerRecognizerComponent,
    SelfType, TypeImplLister, TypeImplListerComponent, TypeParamCounter, TypeParamCounterComponent,
    WrittenArgument, WrittenBound, WrittenTrait, lacks_only_the_context,
};
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{
    GenericArg, GenericBound, Generics, Impl, ItemKind, Path, QPath, TyKind, WherePredicateKind,
};
use rustc_middle::ty::{GenericParamDefKind, Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// Reads the impls from the HIR, which forces no query on an impl.
#[cgp_impl(new ReadContextImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasWrittenImplTypes.{open ContextImpl},
)]
impl<'tcx> ContextImplLister {
    fn context_impls(&self) -> Vec<ContextImpl> {
        let tcx = self.tcx();
        local_trait_impls(tcx)
            .filter_map(|local| {
                let context_param = context_param_span(tcx, local)?;
                let item = tcx.hir_expect_item(local);
                let ItemKind::Impl(imp) = item.kind else {
                    return None;
                };
                let header = imp.of_trait?.trait_ref.path;
                Some(ContextImpl {
                    impl_did: local.to_def_id(),
                    span: item.span,
                    context_param,
                    self_type: self_type(tcx, &imp),
                    header: written_trait(header),
                    is_header_written: header
                        .segments
                        .last()
                        .is_some_and(|segment| !segment.ident.span.from_expansion()),
                    bounds: written_bounds(imp.generics),
                })
            })
            .collect()
    }
}

/// Reads the impls from the HIR.
#[cgp_impl(new ReadImplsForType)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasWrittenImplTypes.{open ImplForType},
)]
impl<'tcx> TypeImplLister {
    fn impls_for_type_at(&self, span: Span) -> Vec<ImplForType> {
        let tcx = self.tcx();
        local_trait_impls(tcx)
            .filter_map(|local| {
                let ItemKind::Impl(imp) = tcx.hir_expect_item(local).kind else {
                    return None;
                };
                if !same_range(imp.self_ty.span, span) {
                    return None;
                }
                let header = imp.of_trait?.trait_ref.path;
                Some(ImplForType {
                    self_type: self_type(tcx, &imp),
                    trait_did: header.res.opt_def_id(),
                    is_header_from_macro: header.span.from_expansion(),
                    params: imp
                        .generics
                        .params
                        .iter()
                        .map(|param| param.name.ident().to_string())
                        .collect(),
                })
            })
            .collect()
    }
}

/// Counts the type parameters among the trait's generics.
#[cgp_impl(new CountOwnTypeParams)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> TypeParamCounter {
    fn type_param_count(&self, trait_did: DefId) -> usize {
        type_param_count(self.tcx(), trait_did)
    }
}

/// Searches the impls of CGP's `IsProviderFor`.
#[cgp_impl(new SearchMarkerImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> MissingMarkerRecognizer {
    fn lacks_marker(&self, provider: DefId, key: Ty) -> bool {
        let tcx = self.tcx();
        let Some(marker) = key.ty_adt_def() else {
            return false;
        };
        let is_type = |ty: Ty, did: DefId| ty.ty_adt_def().is_some_and(|def| def.did() == did);
        // Every program with a component has the trait, so its absence tells nothing.
        find_cgp_trait(tcx, IS_PROVIDER_FOR_TRAIT, CGP_COMPONENT_CRATE).is_some_and(|trait_did| {
            !tcx.all_impls(trait_did).any(|impl_did| {
                let impl_ref = tcx.impl_trait_ref(impl_did).skip_binder();
                is_type(impl_ref.self_ty(), provider)
                    && is_type(impl_ref.args.type_at(1), marker.did())
            })
        })
    }
}

/// Reads the bounds of a local impl from the HIR, as [`names_provider_trait_in_uses`] does.
#[cgp_impl(new ReadMisusedDependency)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> MisusedDependencyRecognizer {
    fn names_provider_trait_in_uses(&self, impl_did: DefId, provider_did: DefId) -> bool {
        names_provider_trait_in_uses(self.tcx(), impl_did, provider_did)
    }
}

/// Whether the local impl `impl_did` bounds its context by the provider trait `provider_did` in the
/// shape that
/// [`ClassifyProviderTraitInUses`](cargo_cgp_trait_misuse::ClassifyProviderTraitInUses) takes,
/// without its context. A call of the paired consumer trait's method in that impl then fails as a
/// consequence of that one mistake. `false` for an impl of another crate.
///
/// Precondition: `impl_did` is an item, such as an impl, and `provider_did` a trait.
pub fn names_provider_trait_in_uses(tcx: TyCtxt<'_>, impl_did: DefId, provider_did: DefId) -> bool {
    let Some(local) = impl_did.as_local() else {
        return false;
    };
    let ItemKind::Impl(imp) = tcx.hir_expect_item(local).kind else {
        return false;
    };
    written_bounds(imp.generics).iter().any(|bound| {
        let kinds = bound.bound.arguments.iter().map(|argument| argument.kind);
        let written_types = kinds.filter(|kind| kind.is_type()).count();
        bound.bounded == BoundedType::Context
            && bound.bound.trait_did == provider_did
            && lacks_only_the_context(written_types, type_param_count(tcx, provider_did))
    })
}

/// The type that the impl `imp` is for.
fn self_type<'tcx>(tcx: TyCtxt<'tcx>, imp: &Impl<'_>) -> SelfType<RustcFactTypes<'tcx>> {
    let TyKind::Path(QPath::Resolved(_, path)) = imp.self_ty.kind else {
        return SelfType::<RustcFactTypes<'tcx>>::Other;
    };
    match path.res.opt_def_id() {
        None => SelfType::<RustcFactTypes<'tcx>>::NoDefinition,
        Some(did) => match tcx.def_kind(did) {
            DefKind::Struct | DefKind::Enum | DefKind::Union => {
                SelfType::<RustcFactTypes<'tcx>>::Provider(did)
            }
            _ => SelfType::<RustcFactTypes<'tcx>>::Other,
        },
    }
}

/// The trait bounds in `generics`, both the inline ones and those of the `where` clause.
fn written_bounds<'tcx>(generics: &Generics<'_>) -> Vec<WrittenBound<RustcFactTypes<'tcx>>> {
    let mut found = Vec::new();
    for predicate in generics.predicates {
        let WherePredicateKind::BoundPredicate(bound) = predicate.kind else {
            continue;
        };
        for generic_bound in bound.bounds {
            if let GenericBound::Trait(poly) = generic_bound
                && let Some(written) = written_trait(poly.trait_ref.path)
            {
                found.push(WrittenBound::<RustcFactTypes<'tcx>> {
                    bounded: bounded_type(bound.bounded_ty),
                    bound: written,
                });
            }
        }
    }
    found
}

/// The trait that `path` names, or `None` when it does not resolve.
fn written_trait<'tcx>(path: &Path<'_>) -> Option<WrittenTrait<RustcFactTypes<'tcx>>> {
    let segment = path.segments.last()?;
    let args = segment.args.map_or(&[][..], |args| args.args);
    let constraints = segment.args.map_or(&[][..], |args| args.constraints);
    let arguments = args.iter().map(|arg| (argument_kind(arg), arg.span()));
    let items = constraints
        .iter()
        .map(|constraint| (ArgumentKind::AssociatedItem, constraint.span));
    Some(WrittenTrait::<RustcFactTypes<'tcx>> {
        trait_did: path.res.opt_def_id()?,
        name: segment.ident.span,
        arguments: arguments
            .chain(items)
            .map(|(kind, span)| WrittenArgument::<RustcFactTypes<'tcx>> { kind, span })
            .collect(),
    })
}

/// What `arg` is.
fn argument_kind(arg: &GenericArg<'_>) -> ArgumentKind {
    match arg {
        GenericArg::Lifetime(_) => ArgumentKind::Lifetime,
        GenericArg::Type(ty) => match type_param_name(ty.as_unambig_ty()) {
            Some(name) if name == CGP_IMPL_CONTEXT_PARAM => ArgumentKind::Context,
            _ => ArgumentKind::Type,
        },
        GenericArg::Const(_) | GenericArg::Infer(_) => ArgumentKind::Other,
    }
}

/// What a bound on `bounded` is on: the generated context is `Self` in a `#[cgp_fn]` impl, or the
/// `__Context__` `#[cgp_impl]` writes for it.
fn bounded_type(bounded: &rustc_hir::Ty<'_>) -> BoundedType {
    if let TyKind::Path(QPath::Resolved(None, path)) = bounded.kind
        && let [segment] = path.segments
        && matches!(segment.ident.name.as_str(), "Self" | CGP_IMPL_CONTEXT_PARAM)
    {
        return BoundedType::Context;
    }
    match type_param_name(bounded) {
        Some(_) => BoundedType::Param,
        None => BoundedType::Other,
    }
}

/// The name of the generic type parameter a HIR type is, or `None` for any other type.
fn type_param_name<'hir>(ty: &rustc_hir::Ty<'hir>) -> Option<&'hir str> {
    let TyKind::Path(QPath::Resolved(None, path)) = ty.kind else {
        return None;
    };
    let Res::Def(DefKind::TyParam, _) = path.res else {
        return None;
    };
    match path.segments {
        [segment] => Some(segment.ident.name.as_str()),
        _ => None,
    }
}

/// How many type parameters the trait `trait_did` declares, `Self` excluded.
fn type_param_count(tcx: TyCtxt<'_>, trait_did: DefId) -> usize {
    let params = &tcx.generics_of(trait_did).own_params;
    params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamDefKind::Type { .. }))
        .count()
        .saturating_sub(1)
}
