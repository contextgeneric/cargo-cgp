//! Reading an ordinary bound on a source error's `ErrorImplKind` that an error raiser puts on it.

use cargo_cgp_error_processing::{ErrorKindFix, ErrorRoute, FormatTrait, Leaf};
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
use rustc_span::sym;

use crate::config::{
    CGP_BASE_TYPES_CRATE, CGP_COMPONENT_CRATE, CGP_ERROR_CRATE, DELEGATE_COMPONENT_TRAIT,
    ERROR_IMPL_KIND_TRAIT, ERROR_RAISER_COMPONENT, ERROR_RAISER_TRAIT, REDIRECT_LOOKUP_TYPE,
};
use crate::resolve::label::render_ty;
use crate::resolve::query::{find_cgp_trait, holds, is_cgp_item, is_local_adt, render_provider};

/// Whether the ordinary bound `leaf_ref` is a source error's `ErrorImplKind` below `parent`, an
/// `ErrorRaiser` obligation: the fact
/// [`bound_leaf_shape`](cargo_cgp_error_processing::bound_leaf_shape) reads after the dispatch
/// fact. A program's own bound on the trait, below any other provider, keeps the ordinary bound.
pub fn error_kind_under_raiser<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> bool {
    is_cgp_item(
        tcx,
        leaf_ref.def_id,
        ERROR_IMPL_KIND_TRAIT,
        CGP_BASE_TYPES_CRATE,
    ) && parent
        .is_some_and(|parent| is_cgp_item(tcx, parent.def_id, ERROR_RAISER_TRAIT, CGP_ERROR_CRATE))
}

/// The [`Leaf::SourceWithoutErrorKind`] for the ordinary bound `leaf_ref` on a source error's
/// `ErrorImplKind`, below `parent`, the raiser's `ErrorRaiser` obligation.
///
/// Precondition: [`error_kind_under_raiser`] holds for `leaf_ref` and `parent`.
pub fn source_without_error_kind_leaf<'tcx>(
    tcx: TyCtxt<'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    parent: ty::TraitRef<'tcx>,
) -> Option<Leaf> {
    let source = tcx.erase_and_anonymize_regions(leaf_ref.self_ty());
    let raiser = tcx.erase_and_anonymize_regions(parent.self_ty());
    let context = parent.args.types().nth(1)?;
    Some(Leaf::SourceWithoutErrorKind {
        source: render_ty(tcx, source),
        context: render_ty(tcx, context),
        fix: ErrorKindFix {
            local: is_local_adt(source),
            format: format_trait(tcx, source),
            route: raiser_route(tcx, context, raiser),
        },
    })
}

/// The formatting trait a raiser that formats `source` would use: `Display` when the solver
/// confirms it, else `Debug`, or `None` when `source` implements neither.
fn format_trait<'tcx>(tcx: TyCtxt<'tcx>, source: Ty<'tcx>) -> Option<FormatTrait> {
    let implements = |name| {
        tcx.get_diagnostic_item(name).is_some_and(|did| {
            holds(
                tcx,
                ty::Binder::dummy(ty::TraitRef::new(tcx, did, [source])).upcast(tcx),
            )
        })
    };
    if implements(sym::Display) {
        Some(FormatTrait::Display)
    } else if implements(sym::Debug) {
        Some(FormatTrait::Debug)
    } else {
        None
    }
}

/// How `context`'s own `DelegateComponent<ErrorRaiserComponent>` entry routes its raiser: a
/// redirect from `open`, or the bare key wired to `raiser` itself. `None` without an entry of
/// that concrete key, as under a namespace's blanket join, and for an entry that names another
/// provider, whose route the help cannot rewrite.
fn raiser_route<'tcx>(
    tcx: TyCtxt<'tcx>,
    context: Ty<'tcx>,
    raiser: Ty<'tcx>,
) -> Option<ErrorRoute> {
    let ty::Adt(context_def, _) = context.kind() else {
        return None;
    };
    let delegate_component = find_cgp_trait(tcx, DELEGATE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE)?;
    let (key, delegate) = tcx.all_impls(delegate_component).find_map(|impl_did| {
        let impl_ref = tcx.impl_trait_ref(impl_did).skip_binder();
        let ty::Adt(self_def, _) = impl_ref.self_ty().kind() else {
            return None;
        };
        let key = impl_ref.args.type_at(1);
        let ty::Adt(key_def, _) = key.kind() else {
            return None;
        };
        if self_def.did() != context_def.did()
            || !is_cgp_item(tcx, key_def.did(), ERROR_RAISER_COMPONENT, CGP_ERROR_CRATE)
        {
            return None;
        }
        let delegate = tcx
            .associated_items(impl_did)
            .in_definition_order()
            .find(|item| matches!(item.kind, ty::AssocKind::Type { .. }))?;
        let delegate = tcx
            .type_of(delegate.def_id)
            .instantiate_identity()
            .skip_norm_wip();
        Some((key, tcx.erase_and_anonymize_regions(delegate)))
    })?;
    let component = render_provider(tcx, key);
    match delegate.kind() {
        ty::Adt(def, _)
            if is_cgp_item(tcx, def.did(), REDIRECT_LOOKUP_TYPE, CGP_COMPONENT_CRATE) =>
        {
            Some(ErrorRoute::Open { component })
        }
        _ if delegate == raiser => Some(ErrorRoute::BareKey {
            component,
            provider: render_provider(tcx, delegate),
        }),
        _ => None,
    }
}
