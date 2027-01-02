//! The trait impls that a diagnostic's spans lie in, and whether a caret inside one is about it.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_caret::{CaretPlace, caret_place};
use cargo_cgp_rustc_handle::byte_range;
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_rustc_method_calls::method_calls_at;
use rustc_middle::ty::{self, Interner as _, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// The local trait-impl blocks (`impl Trait for Ty { … }`) whose source span contains one of the
/// diagnostic's spans: the impls a wiring failure can surface inside, whether the caret lands on
/// the impl header or deep in a method body. A trait impl (not an inherent one) is required
/// because the recovery reads the impl's trait supertraits. The *full* item span is taken from HIR
/// rather than `def_span`, which for an impl covers only the header and would miss a caret inside
/// the body (a forwarding `self.method(..)` call, say).
pub fn enclosing_trait_impls(tcx: TyCtxt<'_>, spans: &[Span]) -> Vec<DefId> {
    let mut impls = Vec::new();
    for local in local_trait_impls(tcx) {
        let impl_span = tcx.hir_expect_item(local).span;
        if spans.iter().any(|&span| impl_span.contains(span)) {
            impls.push(local.to_def_id());
        }
    }
    impls
}

/// Whether one of the diagnostic's primary `spans` is about the impl itself rather than about other
/// code its methods run: a caret on the impl outside every body in it (such as its header), or a
/// caret on a call inside a body to a method with the name of one that the impl's trait or a
/// supertrait declares (a forwarding `self.greet()`, which fails because the supertrait does). An
/// unrelated error inside a body, such as an `Rc` passed to a `Send` bound, is neither, so it keeps
/// its own diagnostic. No span is about an impl of another crate.
pub fn is_about_impl(tcx: TyCtxt<'_>, impl_did: DefId, trait_did: DefId, spans: &[Span]) -> bool {
    let Some(local) = impl_did.as_local() else {
        return false;
    };
    let impl_range = byte_range(tcx.hir_expect_item(local).span);
    let bodies: Vec<ByteRange> = tcx
        .associated_item_def_ids(impl_did)
        .iter()
        .filter_map(|item| tcx.hir_maybe_body_owned_by(item.as_local()?))
        .map(|body| byte_range(body.value.span))
        .collect();
    let place = |span: Span| caret_place(byte_range(span), impl_range, &bodies);
    if spans
        .iter()
        .any(|&span| place(span) == CaretPlace::ImplHeader)
    {
        return true;
    }
    let in_bodies: Vec<Span> = spans
        .iter()
        .copied()
        .filter(|&span| place(span) == CaretPlace::MethodBody)
        .collect();
    if in_bodies.is_empty() {
        return false;
    }
    let traits: Vec<DefId> = std::iter::once(trait_did)
        .chain(tcx.supertrait_def_ids(trait_did))
        .collect();
    method_calls_at(tcx, &in_bodies).iter().any(|call| {
        traits.iter().any(|&trait_did| {
            tcx.associated_items(trait_did)
                .filter_by_name_unhygienic(call.method)
                .any(|item| matches!(item.kind, ty::AssocKind::Fn { .. }))
        })
    })
}
