//! Deciding whether a failed check names a type that is no component's key.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_facts::{
    CanFindKeyedTrait, CanPrintTyByOwnName, CanPrintTyWithLifetimes, CanResolveProjection,
    HasDefIdType, HasSpanType, HasTyType,
};
use cgp::prelude::*;

use crate::unmet_requirement::is_for_context;
use crate::{CanFindCheckImpls, CheckImpl, CheckOfNonComponent, HasCheckImplType};

/// The entry of a check table at `caret` that names a type which is no component's key, with the
/// check trait of its table, or `None` when the failed check there is no such entry, which leaves
/// the diagnostic to the later stages.
///
/// The mistake names the type and not the text at `caret`, since the caret of an entry with a list
/// of parameters is on one of them. It names the type as the compiler prints it, so two entries of
/// one table whose types share a name give two mistakes that differ.
///
/// Postcondition: every check at `caret` on the context that the mistake names is of its type, and
/// a check macro of CGP's wrote each. An entry that lists another key too, which can fail for a
/// reason of its own, is left. One that the program writes by hand is left as well. Where one macro
/// of the program writes the tables of several contexts, the mistake is on the one that `unmet`
/// names, the requirement that the message says is not met.
///
/// An associated type in the place of the key counts as the type that it stands for, which can be a
/// component's key. One that the program does not settle, such as `T::Key`, is left. The mistake
/// names the associated type and not what it stands for.
#[cgp_fn]
#[uses(
    CanFindCheckImpls,
    CanResolveProjection,
    CanFindKeyedTrait,
    CanPrintTyByOwnName,
    CanPrintTyWithLifetimes
)]
#[use_type(
    HasSpanType.Span,
    HasTyType.Ty,
    HasDefIdType.DefId,
    HasCheckImplType.{open CheckImpl},
)]
pub fn classify_check_of_non_component(
    &self,
    caret: Span,
    unmet: Option<&str>,
) -> Option<(DefId, CheckOfNonComponent)> {
    let mut checks: Vec<CheckImpl> = self.check_impls_at(caret);
    let context = checks.first()?.context;
    if checks.iter().any(|check| check.context != context) {
        let unmet = unmet?;
        checks.retain(|check| is_for_context(unmet, &self.print_ty_with_lifetimes(check.context)));
    }
    let first = checks.first()?;
    let is_one_mistake = checks.iter().all(|check| {
        check.component == first.component && check.context == first.context && check.form.is_some()
    });
    if !is_one_mistake {
        return None;
    }
    let key: Ty = self.resolve_projection(first.component)?;
    if self.provider_trait_keyed_by(key).is_some() {
        return None;
    }
    let mistake = CheckOfNonComponent {
        context: self.print_ty_by_own_name(first.context),
        key: self.print_ty_with_lifetimes(first.component),
    };
    Some((first.check_trait, mistake))
}
