//! Writing the `type` statement that can stand in place of an entry.

use cargo_cgp_facts::{
    CanListWiringEntries, CanReadComponentKey, CanReadDelegate, CanRenderTy, HasDefIdType,
    HasTraitRefType, HasTyType, HasWiringEntryType, WiringEntry,
};
use cargo_cgp_wiring::CanWriteTypeStatement;
use cgp::prelude::*;

use crate::{
    Adapter, CanReadAdapters, CanReadProviderSlot, EntryStatement, HasProviderSlotType,
    ProviderSlot,
};

/// The `type` statement that binds the type that `parent` is on, where an entry wires it as the
/// provider of an abstract type. `adapters` are those that make the type a provider there.
///
/// Postcondition: `Some` only when CGP's `UseType` is the one adapter, the context of `parent` has
/// an entry that maps the component's key to the type, and the context can write a short name of
/// the key. The statement then wires what the entry with the adapter would. An entry by a path, or
/// one in another table, gives none: a statement on the plain key would stand beside it, where it
/// can conflict with the namespace that redirects the key.
///
/// Precondition: that of [`CanRenderTy`].
#[cgp_fn(CanWriteEntryStatement)]
#[uses(
    CanReadProviderSlot,
    CanReadComponentKey,
    CanReadAdapters,
    CanListWiringEntries,
    CanReadDelegate,
    CanWriteTypeStatement,
    CanRenderTy
)]
#[use_type(
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProviderSlotType.{open ProviderSlot},
    HasWiringEntryType.{open WiringEntry},
)]
pub fn entry_statement(&self, parent: TraitRef, adapters: &[Adapter]) -> Option<EntryStatement> {
    let [adapter] = adapters else {
        return None;
    };
    let slot: ProviderSlot = self.provider_slot(parent)?;
    let context = slot.context?;
    let key = self.component_key_of(slot.provider_trait)?;
    let found = self.adapters_to(slot.provider_trait);
    let use_type = found.into_iter().find(|&found| self.is_use_type(found))?;
    if self.render_ty(self.adapted(use_type, slot.provider)) != adapter.ty {
        return None;
    }
    let entries: Vec<WiringEntry> = self.wiring_entries(context);
    let is_wired_so = |entry: &WiringEntry| {
        entry.key == key && self.delegate_of(entry.impl_did) == Some(slot.provider)
    };
    if !entries.iter().any(is_wired_so) {
        return None;
    }
    Some(EntryStatement {
        statement: self.type_statement(context, key)?,
        ty: self.render_ty(slot.provider),
    })
}
