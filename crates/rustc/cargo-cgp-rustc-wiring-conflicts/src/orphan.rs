//! Reading from the compiler what the decision on an orphan-rule error asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-conflicts.md`.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, CGP_MACRO_NAME_PREFIX, DELEGATE_COMPONENT_TRAIT, NAMESPACE_TABLE_PARAM,
};
use cargo_cgp_rustc_handle::{HasTcx, byte_range, is_cgp_item};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_macro_impls::is_from_macro_of_cgp;
use cargo_cgp_rustc_namespaces::is_namespace_lookup_trait;
use cargo_cgp_wiring_conflicts::{
    CgpMacroSpanRecognizer, CgpMacroSpanRecognizerComponent, HasOrphanCandidateType,
    OrphanCandidate, OrphanCandidateLister, OrphanCandidateListerComponent, OrphanTrigger,
    OrphanTriggerReader, OrphanTriggerReaderComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// Lists the registrations by a scan of the crate's impls.
#[cgp_impl(new ListOrphanImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasOrphanCandidateType.{open OrphanCandidate},
)]
impl<'tcx> OrphanCandidateLister {
    fn orphan_candidates(&self) -> Vec<OrphanCandidate> {
        let tcx = self.tcx();
        orphan_impls(tcx)
            .into_iter()
            .map(|(impl_did, trait_did, key)| OrphanCandidate {
                impl_did,
                trait_did,
                key,
                range: byte_range(tcx.def_span(impl_did)),
            })
            .collect()
    }
}

/// Reads the definition of each macro that a span comes from.
#[cgp_impl(new RecognizeByMacroDefinition)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasSpanType.{Span = Span})]
impl<'tcx> CgpMacroSpanRecognizer {
    fn is_from_cgp_macro(&self, span: Span) -> bool {
        is_from_cgp_macro(self.tcx(), span)
    }
}

/// Reads the construct off the name of the table parameter that it generated.
#[cgp_impl(new ReadTriggerOfTableParam)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> OrphanTriggerReader {
    fn orphan_trigger(&self, impl_did: DefId) -> OrphanTrigger {
        orphan_trigger(self.tcx(), impl_did)
    }
}

/// Every local impl of a foreign namespace-lookup trait for a foreign key, given with its trait and
/// its key, in the order of [`local_trait_impls`]. An impl of `DelegateComponent`, one for a bare
/// type parameter, and one with a local type among the trait's arguments are left out. The orphan
/// rule rejects each that is listed, apart from one with a key or an argument that
/// [`is_local_type`] does not count as local but the rule does. It also rejects an impl that names
/// a parameter of its own before a local argument, which is not listed.
fn orphan_impls(tcx: TyCtxt<'_>) -> Vec<(DefId, DefId, Ty<'_>)> {
    let mut impls = Vec::new();
    for local in local_trait_impls(tcx) {
        let impl_did = local.to_def_id();
        let trait_ref = tcx.impl_trait_ref(impl_did).skip_binder();
        let trait_did = trait_ref.def_id;
        // Foreign namespace trait: a local one would be no orphan (you may implement your own
        // trait for anything). Recognized by the single-`Delegate` fingerprint, so a downstream
        // crate's own namespace trait is treated the same as CGP's built-in `DefaultNamespace`.
        // `DelegateComponent` has that shape too, but its `Self` is a wiring table, not a key.
        if trait_did.is_local()
            || !is_namespace_lookup_trait(tcx, trait_did)
            || is_cgp_item(
                tcx,
                trait_did,
                DELEGATE_COMPONENT_TRAIT,
                CGP_COMPONENT_CRATE,
            )
        {
            continue;
        }
        // Foreign key: a component marker, a `PathCons<…>` path, or a per-type default's type,
        // defined in another crate or built in. A local key would be covered and again no orphan,
        // and a generic parameter is a blanket impl rather than a registration.
        let key = trait_ref.self_ty();
        if matches!(key.kind(), ty::Param(_)) || is_local_type(key) {
            continue;
        }
        // A local type among the trait's arguments covers the impl as well, as the local component
        // of `impl DefaultImpls1<LocalComponent, __Components__> for String` does: a legal per-type
        // registration, whatever its key. A macro writes its own parameter last, after that type.
        if trait_ref.args.types().skip(1).any(is_local_type) {
            continue;
        }
        impls.push((impl_did, trait_did, key));
    }
    impls
}

/// Whether `span` comes from a CGP macro's expansion. Every construct that registers into a
/// namespace is a `cgp_`-named macro of CGP's proc-macro crate.
fn is_from_cgp_macro(tcx: TyCtxt<'_>, span: Span) -> bool {
    is_from_macro_of_cgp(tcx, span, |name| name.starts_with(CGP_MACRO_NAME_PREFIX))
}

/// Whether `ty` is a type this crate defines, through any references, which the orphan rule looks
/// through. The rule also looks through `Box` and `Pin`, and counts the object of a local trait as
/// local. Those are not read, so a legal registration for such a key is listed as a rejected one.
fn is_local_type(ty: Ty<'_>) -> bool {
    match ty.kind() {
        ty::Adt(def, _) => def.did().is_local(),
        ty::Ref(_, inner, _) => is_local_type(inner),
        _ => false,
    }
}

/// Which construct generated the impl, read from its own machinery type parameter: a
/// `cgp_namespace!` re-open names it `__Table__`, while a `#[default_impl]`/`#[prefix]`
/// registration names it `__Components__`. The name is a reserved identifier the CGP macros emit,
/// so it is a reliable, `DefId`-independent discriminator. An impl with neither, which the program
/// wrote, reads as a registration.
fn orphan_trigger(tcx: TyCtxt<'_>, impl_did: DefId) -> OrphanTrigger {
    let is_table = tcx.generics_of(impl_did).own_params.iter().any(|param| {
        matches!(param.kind, ty::GenericParamDefKind::Type { .. })
            && param.name.as_str() == NAMESPACE_TABLE_PARAM
    });
    if is_table {
        OrphanTrigger::Reopen
    } else {
        OrphanTrigger::Register
    }
}
