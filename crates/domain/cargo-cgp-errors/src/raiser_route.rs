//! Finding how a context's wiring routes its error raiser.

use cargo_cgp_facts::{
    CanListWiringEntries, CanPrintTy, CanReadRedirect, HasTyType, HasWiringEntryType, WiringEntry,
};
use cgp::prelude::*;

use crate::ErrorRoute;

/// Reading the entry that wires the error raiser.
#[cgp_component(RaiserEntryReader)]
#[prefix(@cargo_cgp.errors in DefaultNamespace)]
#[use_type(HasTyType.Ty, HasWiringEntryType.WiringEntry)]
pub trait CanReadRaiserEntry {
    /// The type that `entry` maps its key to, with its lifetimes erased, when the key is CGP's
    /// `ErrorRaiserComponent`: a raiser, a table, or a redirect. `None` for any other key, a
    /// program's own of that name included, and for the entry for every key that the join of a
    /// namespace is.
    ///
    /// The type is the one that the entry writes, so on a generic table it can hold a parameter of
    /// the table.
    fn raiser_delegate(&self, entry: &WiringEntry) -> Option<Ty>;
}

/// How `context`'s own wiring routes the raiser `raiser`, in a form that a `help` can rewrite.
///
/// Postcondition: the first entry of the raiser's key decides. Where it is a redirect, the route is
/// its path, also when `raiser` is that redirect itself. Where it names `raiser` as another
/// provider, the route is the key with it. `None` where the entry names another provider, or a
/// redirect whose path has no spelling, and where the context has no entry of the key.
///
/// The entries are those that [`CanListWiringEntries`] lists for `context`, so one of another
/// instance of a generic context does not count. An entry whose provider holds a parameter of
/// the context names no `raiser`, which has a type in its place.
///
/// Precondition: the lifetimes of `raiser` are erased, and that of [`CanPrintTy`].
///
/// A redirect reads the entry of a source under its path, with the source as the next segment. This
/// is assumed from how `open` and a `=> @path` entry are written out.
#[cgp_fn(CanFindRaiserRoute)]
#[uses(CanListWiringEntries, CanReadRaiserEntry, CanReadRedirect, CanPrintTy)]
#[use_type(HasTyType.Ty, HasWiringEntryType.{open WiringEntry})]
pub fn raiser_route(&self, context: Ty, raiser: Ty) -> Option<ErrorRoute> {
    let (key, delegate) = self
        .wiring_entries(context)
        .iter()
        .find_map(|entry: &WiringEntry| Some((entry.key, self.raiser_delegate(entry)?)))?;
    if let Some(path) = self.redirect_path(delegate) {
        return Some(ErrorRoute::Redirect { path });
    }
    (delegate == raiser).then(|| ErrorRoute::BareKey {
        component: self.print_ty(key),
        provider: self.print_ty(delegate),
    })
}
