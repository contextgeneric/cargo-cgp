//! Naming the cause that an entry missing from a table is, with the facts that its `help`s state.

use cargo_cgp_facts::{CanNameType, CanPrintTy, CanRecognizeNil, HasTyType};
use cgp::prelude::*;

use crate::{
    CanDecideMissingRoute, CanDecideMissingSegment, CanFindSimilarWiredKey, CanListPathSegments,
    CanRenderPath, MissingDispatchEntry, MissingRedirectWiring, MissingRedirectWiringFix,
    MissingWiring, MissingWiringFix, NilPayloadFix,
};

/// The cause that the context `context` has no entry for `component`, the key of a component.
///
/// Postcondition: the cause names the key as the compiler prints it, with its module where another
/// item has the same name. The near miss is one of the key's own name, or of the printed form of a
/// key that is no struct.
#[cgp_fn(CanNameMissingComponent)]
#[uses(CanNameType, CanPrintTy, CanFindSimilarWiredKey, CanDecideMissingRoute)]
#[use_type(HasTyType.Ty)]
pub fn missing_component(&self, context: Ty, component: Ty) -> MissingWiring {
    let name = self
        .type_name(component)
        .unwrap_or_else(|| self.print_ty(component));
    MissingWiring {
        owner: self.print_ty(context),
        fix: MissingWiringFix {
            similar: self.similar_wired_key(context, &name),
            routing: self.missing_route(context, component),
        },
        component: self.print_ty(component),
    }
}

/// The cause that no entry of the context `context` ends the redirect path `path`, which a lookup
/// in the context's own table read.
///
/// Postcondition: the cause has the near miss of the path among the keys of the context, and the
/// generic key in its place where the near miss lacks a parameter's segment. A path without a
/// spelling has neither. The cause also says whether the last segment of the path is `Nil`, the
/// payload that a dispatch step looks up for a variant without a field. The variant itself is named
/// later, by the walk that passes the step.
#[cgp_fn(CanNameMissingPath)]
#[uses(
    CanRenderPath,
    CanFindSimilarWiredKey,
    CanDecideMissingSegment,
    CanPrintTy,
    CanListPathSegments,
    CanRecognizeNil
)]
#[use_type(HasTyType.Ty)]
pub fn missing_path(&self, context: Ty, path: Ty) -> MissingRedirectWiring {
    let spelled = self.render_path(path);
    let similar = spelled.and_then(|spelled| self.similar_wired_key(context, &spelled));
    let segment = similar
        .as_deref()
        .and_then(|near| self.near_miss_segment(context, path, near));
    let segments = self.path_segments(path);
    MissingRedirectWiring {
        path: self.print_ty(path),
        context: self.print_ty(context),
        fix: MissingRedirectWiringFix {
            similar,
            segment,
            nil_payload: NilPayloadFix {
                nil_key: segments.last().is_some_and(|last| self.is_nil(*last)),
                variant: None,
            },
        },
    }
}

/// The cause that `table`, a provider's own, has no entry for `key`, which may be a component's
/// key, a path, or a type to dispatch on, and is named in full.
#[cgp_fn(CanNameMissingEntry)]
#[uses(CanPrintTy)]
#[use_type(HasTyType.Ty)]
pub fn missing_entry(&self, table: Ty, key: Ty) -> MissingDispatchEntry {
    MissingDispatchEntry {
        key: self.print_ty(key),
        table: self.print_ty(table),
    }
}
