//! Deciding whether a failed check names a type that is no component's key.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_facts::{
    CanFindKeyedTrait, CanPrintTyByOwnName, CanResolveProjection, HasSpanType, HasTyType,
};
use cgp::prelude::*;

use crate::{
    CanFindCheckImpls, CanRecognizeTableCheck, CheckImpl, CheckOfNonComponent, HasCheckImplType,
};

/// The entry of a check table at `caret` that names a type which is no component's key, or `None`
/// when the failed check there is no such entry, which leaves the diagnostic to the later stages.
///
/// The mistake names the type and not the text at `caret`, since the caret of an entry with a list
/// of parameters is on one of them.
///
/// Postcondition: every check at `caret` is of the type and the context that the mistake names, and
/// a check macro of CGP's wrote each. Several keys can stand at one place, and the error does not
/// say which of them it is about. So an entry that lists another key too, which can fail for a
/// reason of its own, is left. One that the program writes by hand is left as well.
///
/// An associated type in the place of the key counts as the type that it stands for, which can be a
/// component's key. One that the program does not settle, such as `T::Key`, is left. The mistake
/// names the associated type and not what it stands for.
#[cgp_fn]
#[uses(
    CanFindCheckImpls,
    CanRecognizeTableCheck,
    CanResolveProjection,
    CanFindKeyedTrait,
    CanPrintTyByOwnName
)]
#[use_type(HasSpanType.Span, HasTyType.Ty, HasCheckImplType.{open CheckImpl})]
pub fn classify_check_of_non_component(&self, caret: Span) -> Option<CheckOfNonComponent> {
    let checks: Vec<CheckImpl> = self.check_impls_at(caret);
    let first = checks.first()?;
    let is_one_mistake = checks.iter().all(|check| {
        check.component == first.component
            && check.context == first.context
            && self.is_table_check(check.impl_did)
    });
    if !is_one_mistake {
        return None;
    }
    let key: Ty = self.resolve_projection(first.component)?;
    if self.provider_trait_keyed_by(key).is_some() {
        return None;
    }
    Some(CheckOfNonComponent {
        context: self.print_ty_by_own_name(first.context),
        key: self.print_ty_by_own_name(first.component),
    })
}
