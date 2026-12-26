//! The orphan rule's view of a type.

use rustc_middle::ty::{self, Ty};

/// Whether `ty` is a type this crate defines, through any references, which the orphan rule looks
/// through. The rule also looks through `Box` and `Pin`, and counts the object of a local trait as
/// local. Those are not read, so such a type counts as foreign here.
pub fn is_local_to_orphan_rule(ty: Ty<'_>) -> bool {
    match ty.kind() {
        ty::Adt(def, _) => def.did().is_local(),
        ty::Ref(_, inner, _) => is_local_to_orphan_rule(inner),
        _ => false,
    }
}
