//! The question of whether the text of a type leaves out a lifetime.

use cgp::prelude::*;

use crate::HasTyType;

/// Telling whether the text of a type leaves out a lifetime that a declaration needs.
#[cgp_component(OmittedLifetimeChecker)]
#[use_type(HasTyType.Ty)]
pub trait CanCheckOmittedLifetime {
    /// Whether the text that [`CanPrintTy`](crate::CanPrintTy) gives `ty` leaves out a lifetime
    /// that a struct has to name for a field of the type: that of a reference, `&str`, or an
    /// argument of a path, `View<'_>`. It counts at any depth, and `'static` counts as well, since
    /// the text has none.
    ///
    /// A lifetime that the type binds itself, as in `fn(&u8)`, needs no name. Neither does the one
    /// of a trait object, as in `Box<dyn Fn()>`, which has a default.
    fn omits_lifetime(&self, ty: Ty) -> bool;
}
