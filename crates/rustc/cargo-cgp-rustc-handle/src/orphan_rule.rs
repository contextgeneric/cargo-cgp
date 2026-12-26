//! The orphan rule's view of a type.

use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

/// Whether the orphan rule counts `ty` as a type of the crate being compiled: a struct, enum, or
/// union that the crate defines, whatever its arguments are, or the object of a trait that it
/// defines. The rule looks through a reference and through a type that is `#[fundamental]`, such as
/// `Box` and `Pin`, at any depth.
///
/// The compiler asks this of a type whose associated types it has replaced by what they stand for.
/// This function does not replace them, so an associated type counts as foreign here.
pub fn is_local_to_orphan_rule(ty: Ty<'_>) -> bool {
    match ty.kind() {
        ty::Adt(def, _) if def.did().is_local() => true,
        ty::Adt(def, args) if def.is_fundamental() => {
            args.types().next().is_some_and(is_local_to_orphan_rule)
        }
        ty::Ref(_, inner, _) => is_local_to_orphan_rule(inner),
        ty::Dynamic(bounds, ..) => bounds.principal_def_id().is_some_and(DefId::is_local),
        _ => false,
    }
}
