//! Finding the wiring entry or the `#[cgp_impl]` header a name sits in.
//!
//! `delegate_components!` keeps the key and the value the user wrote as the spans of the generated
//! `impl DelegateComponent<Key> for Context { type Delegate = Value; }`, and
//! `#[cgp_impl(Provider)]` keeps the provider's span as the impl's `Self` type. A name that does
//! not resolve carries no trace of the macro in its own span, so the position is read back from the
//! HIR.

use cargo_cgp_item_names::{
    CGP_BASE_TYPES_CRATE, CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT, IS_PROVIDER_FOR_TRAIT,
    PATH_CONS_TYPE, SYMBOL_TYPE,
};
use cargo_cgp_rustc_handle::{RustcFactTypes, is_cgp_item, same_range};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_macro_impls::has_context_param;
use cargo_cgp_wiring_names::{EntryKey, NameSlot, OtherEntry};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{GenericArg, ImplItemKind, ItemKind, QPath, TyKind};
use rustc_middle::ty::TyCtxt;
use rustc_middle::ty::fast_reject::DeepRejectCtxt;
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// The places in the wiring entries and the `#[cgp_impl]` headers that are exactly the type at
/// `span`: the trait argument or the unresolved `Delegate` type of a `DelegateComponent` impl (by
/// `DefId`, from the `cgp-component` crate), a type inside the `@`-path of either, or the
/// unresolved `Self` type of an impl declaring the reserved `__Context__` parameter. An impl of
/// `IsProviderFor` does not count as a header, since a wiring entry writes one for its table too.
pub fn name_slots_at<'tcx>(tcx: TyCtxt<'tcx>, span: Span) -> Vec<NameSlot<RustcFactTypes<'tcx>>> {
    let mut slots: Vec<NameSlot<RustcFactTypes<'tcx>>> = Vec::new();
    for local in local_trait_impls(tcx) {
        let ItemKind::Impl(imp) = tcx.hir_expect_item(local).kind else {
            continue;
        };
        let Some(header) = imp.of_trait else {
            continue;
        };
        let impl_did = local.to_def_id();
        if let Some(key_ty) = trait_key(tcx, &header.trait_ref, DELEGATE_COMPONENT_TRAIT) {
            let key = entry_key(key_ty);
            if same_range(key_ty.span, span) {
                slots.push(NameSlot::<RustcFactTypes<'tcx>>::Key { key, impl_did });
            }
            let values =
                imp.items
                    .iter()
                    .filter_map(|&item_id| match tcx.hir_impl_item(item_id).kind {
                        ImplItemKind::Type(value) => Some(value),
                        _ => None,
                    });
            if values
                .clone()
                .any(|value| same_range(value.span, span) && is_unresolved(value))
            {
                slots.push(NameSlot::<RustcFactTypes<'tcx>>::Value { key, impl_did });
            }
            let paths = std::iter::once((key_ty, false)).chain(values.map(|value| (value, true)));
            for (path, in_value) in paths {
                if let Some(whole_segment) = path_segment_at(tcx, path, span, false) {
                    slots.push(NameSlot::<RustcFactTypes<'tcx>>::Inside {
                        key,
                        impl_did,
                        in_value,
                        whole_segment,
                    });
                }
            }
        } else if trait_key(tcx, &header.trait_ref, IS_PROVIDER_FOR_TRAIT).is_none()
            && has_context_param(tcx, local)
            && same_range(imp.self_ty.span, span)
            && matches!(imp.self_ty.kind, TyKind::Path(QPath::Resolved(None, path)) if path.res == Res::Err)
        {
            slots.push(NameSlot::<RustcFactTypes<'tcx>>::CgpImplProvider);
        }
    }
    slots
}

/// The most that an entry of the crate other than `impl_did` wires the key `item`, also by an alias
/// of it, for the types of `impl_did`'s. An entry whose key is a parameter is for every key.
pub fn other_entry(tcx: TyCtxt<'_>, impl_did: DefId, item: DefId) -> OtherEntry {
    let table = |did: DefId| tcx.type_of(did).instantiate_identity().skip_norm_wip();
    let of_impl = table(impl_did);
    let others = local_trait_impls(tcx).filter_map(|local| {
        let other = local.to_def_id();
        let ItemKind::Impl(imp) = tcx.hir_expect_item(local).kind else {
            return None;
        };
        let key = trait_key(tcx, &imp.of_trait?.trait_ref, DELEGATE_COMPONENT_TRAIT)?;
        let key = keyed_item(tcx, key)?;
        let for_every_key = tcx.def_kind(key) == DefKind::TyParam;
        if other == impl_did || (key != item && !for_every_key) {
            return None;
        }
        let of_other = table(other);
        if of_other == of_impl && !for_every_key {
            return Some(OtherEntry::ForSame);
        }
        DeepRejectCtxt::relate_infer_infer(tcx)
            .types_may_unify(of_impl, of_other)
            .then_some(OtherEntry::ForSome)
    });
    others.max().unwrap_or(OtherEntry::None)
}

/// The definition that the key `ty` names, behind an alias of it.
pub fn keyed_item(tcx: TyCtxt<'_>, ty: &rustc_hir::Ty<'_>) -> Option<DefId> {
    entry_key(ty).item.map(|item| behind_alias(tcx, item))
}

/// The struct or enum that the type alias `item` stands for, or `item` itself when it is no alias
/// or stands for another kind of type.
fn behind_alias(tcx: TyCtxt<'_>, item: DefId) -> DefId {
    if tcx.def_kind(item) != DefKind::TyAlias {
        return item;
    }
    let ty = tcx.type_of(item).instantiate_identity().skip_norm_wip();
    ty.ty_adt_def().map_or(item, |def| def.did())
}

/// Whether `ty` is a path that resolves to nothing.
fn is_unresolved(ty: &rustc_hir::Ty<'_>) -> bool {
    matches!(ty.kind, TyKind::Path(QPath::Resolved(None, path)) if path.res == Res::Err)
}

/// The key that `trait_ref` names when it is one of `trait_name`, a trait of the `cgp-component`
/// crate whose first type argument is a component's key, or `None` for another trait.
pub fn trait_key<'hir>(
    tcx: TyCtxt<'hir>,
    trait_ref: &rustc_hir::TraitRef<'hir>,
    trait_name: &str,
) -> Option<&'hir rustc_hir::Ty<'hir>> {
    let trait_did = trait_ref.path.res.opt_def_id()?;
    if !is_cgp_item(tcx, trait_did, trait_name, CGP_COMPONENT_CRATE) {
        return None;
    }
    let args = trait_ref.path.segments.last()?.args?;
    args.args.iter().find_map(|arg| match arg {
        GenericArg::Type(ty) => Some(ty.as_unambig_ty()),
        _ => None,
    })
}

/// The key of the wiring entry `impl_did` as the source has it. The macro gives the type of an
/// `@`-path the span of its whole call, so a path is put together from its segments. The spine ends
/// with a parameter of the macro's own.
pub fn written_key(tcx: TyCtxt<'_>, impl_did: DefId) -> Option<String> {
    let ItemKind::Impl(imp) = tcx.hir_expect_item(impl_did.as_local()?).kind else {
        return None;
    };
    let key = trait_key(tcx, &imp.of_trait?.trait_ref, DELEGATE_COMPONENT_TRAIT)?;
    let mut segments: Vec<String> = Vec::new();
    let mut spine = key;
    while let Some((segment, rest)) = path_cons(tcx, spine) {
        segments.push(written_segment(tcx, segment)?);
        spine = rest;
    }
    if segments.is_empty() {
        return tcx.sess.source_map().span_to_snippet(key.span).ok();
    }
    Some(format!("@{}", segments.join(".")))
}

/// The segment `ty` of a path as the source has it. The macro keeps the tokens of a type, and
/// writes a name in lowercase as a `Symbol`, whose arguments alone have the span of the name. They
/// have the span of a string when the program writes the segment as `Symbol!("Name")` itself.
fn written_segment(tcx: TyCtxt<'_>, ty: &rustc_hir::Ty<'_>) -> Option<String> {
    let text = |span: Span| tcx.sess.source_map().span_to_snippet(span).ok();
    let symbol_args = match ty.kind {
        TyKind::Path(QPath::Resolved(None, path)) => path
            .res
            .opt_def_id()
            .filter(|&did| is_cgp_item(tcx, did, SYMBOL_TYPE, CGP_BASE_TYPES_CRATE))
            .and(path.segments.last())
            .and_then(|segment| segment.args),
        _ => None,
    };
    symbol_args
        .and_then(|args| text(args.span_ext()?))
        .filter(|name| !name.starts_with('"'))
        .or_else(|| text(ty.span))
}

/// The first segment and the rest of the path that `ty` is the type of, or `None` when it is no
/// `PathCons`.
fn path_cons<'hir>(
    tcx: TyCtxt<'hir>,
    ty: &rustc_hir::Ty<'hir>,
) -> Option<(&'hir rustc_hir::Ty<'hir>, &'hir rustc_hir::Ty<'hir>)> {
    let TyKind::Path(QPath::Resolved(None, path)) = ty.kind else {
        return None;
    };
    if !is_cgp_item(
        tcx,
        path.res.opt_def_id()?,
        PATH_CONS_TYPE,
        CGP_BASE_TYPES_CRATE,
    ) {
        return None;
    }
    let mut types = path
        .segments
        .last()?
        .args?
        .args
        .iter()
        .filter_map(|arg| match arg {
            GenericArg::Type(arg) => Some(arg.as_unambig_ty()),
            _ => None,
        });
    Some((types.next()?, types.next()?))
}

/// The key `ty` of an entry, with what it names.
pub fn entry_key<'tcx>(ty: &rustc_hir::Ty<'_>) -> EntryKey<RustcFactTypes<'tcx>> {
    // A bare trait in a type position lowers to a trait object, or to a path in an edition that
    // still accepts one.
    let res = match ty.kind {
        TyKind::TraitObject([bound], _) => Some(bound.trait_ref.path.res),
        TyKind::Path(QPath::Resolved(None, path)) => Some(path.res),
        _ => None,
    };
    let (item, trait_did): (Option<DefId>, Option<DefId>) = match res {
        Some(Res::Def(DefKind::Trait, did)) => (None, Some(did)),
        Some(Res::Def(_, did)) => (Some(did), None),
        _ => (None, None),
    };
    EntryKey::<RustcFactTypes<'tcx>> { item, trait_did }
}

/// Whether the unresolved type at `span` sits inside the path spine of `ty`, a `PathCons` chain
/// that `delegate_components!` builds from an `@`-path, and if so whether it is a whole segment of
/// the path (the first argument of a `PathCons`) rather than nested in a segment's generic
/// arguments. The macro gives the spine its own span and each segment the span the user wrote, so
/// the unresolved type is found by its own span, as a path that resolves to nothing. `in_spine`
/// says whether an enclosing type is already a `PathCons`.
fn path_segment_at<'hir>(
    tcx: TyCtxt<'hir>,
    ty: &rustc_hir::Ty<'hir>,
    span: Span,
    in_spine: bool,
) -> Option<bool> {
    let TyKind::Path(QPath::Resolved(None, path)) = ty.kind else {
        return None;
    };
    if path.res == Res::Err && same_range(ty.span, span) {
        return in_spine.then_some(false);
    }
    if let Some((segment, rest)) = path_cons(tcx, ty) {
        if let TyKind::Path(QPath::Resolved(None, segment_path)) = segment.kind
            && segment_path.res == Res::Err
            && same_range(segment.span, span)
        {
            return Some(true);
        }
        return path_segment_at(tcx, segment, span, true)
            .or_else(|| path_segment_at(tcx, rest, span, true));
    }
    let args = path.segments.iter().filter_map(|segment| segment.args);
    let mut types = args.flat_map(|args| args.args).filter_map(|arg| match arg {
        GenericArg::Type(arg) => Some(arg.as_unambig_ty()),
        _ => None,
    });
    types.find_map(|arg| path_segment_at(tcx, arg, span, in_spine))
}
