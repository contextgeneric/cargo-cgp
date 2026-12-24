//! A `for` loop in a wiring table whose key does not use the loop's key variable.

use cargo_cgp_error_processing::LoopKeyWithoutVariable;
use cargo_cgp_wiring_key::WiringKey;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::Span;

use crate::resolve::query::{
    describe_key, impls_declaring_param_at, is_namespace_lookup_trait, is_wiring_entry_trait,
};

/// The `for` loop an `E0207` at `primary_span` is about, when the unconstrained parameter there
/// belongs to an entry a loop generated. `for <T, Provider> in Table { Key: Provider }` lowers to a
/// `DelegateComponent<Key>` impl on the context (and its `IsProviderFor` twin) bounded by
/// `T: Table<…, Delegate = Provider>`, so a key that does not mention `T` leaves both variables
/// unconstrained, and rustc reports each. The loop's key variable is the `Self` of that namespace
/// bound. `None` when the impl declaring the parameter is not such an entry.
pub fn detect_loop_key_without_variable(
    tcx: TyCtxt<'_>,
    primary_span: Span,
) -> Option<LoopKeyWithoutVariable> {
    for (impl_did, _, trait_ref) in impls_declaring_param_at(tcx, primary_span) {
        if !is_wiring_entry_trait(tcx, trait_ref.def_id) {
            continue;
        }
        // `DelegateComponent<Key> for Context` and `IsProviderFor<Key, …> for Context` both carry
        // the key as their first argument after `Self`.
        let key = trait_ref.args.type_at(1);
        let variable = tcx
            .clauses_of(impl_did)
            .clauses
            .iter()
            .filter_map(|(clause, _)| clause.as_trait_clause())
            .map(|bound| bound.skip_binder())
            .find(|bound| {
                matches!(bound.self_ty().kind(), ty::Param(_))
                    && is_namespace_lookup_trait(tcx, bound.def_id())
                    && !key.walk().any(|arg| arg.as_type() == Some(bound.self_ty()))
            })?
            .self_ty();
        // An `E0207` is emitted before anything has printed a type with trimmed paths, and the
        // first such print records itself on the diagnostic context, whose lock the emitter holds.
        // So these print each type by its own name, which needs no such record; two same-named
        // types in different modules then read alike.
        return with_forced_trimmed_paths!({
            let key = match describe_key(tcx, key, impl_did)? {
                WiringKey::Path(text) | WiringKey::Component(text) | WiringKey::Type(text) => text,
                WiringKey::Blanket(_) => return None,
            };
            Some(LoopKeyWithoutVariable {
                context: trait_ref.self_ty().to_string(),
                variable: variable.to_string(),
                key,
            })
        });
    }
    None
}
