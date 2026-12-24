//! Deciding where in the wiring a name sits, and whether a key names a consumer trait.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{
    CanFindProviderTrait, CanNameItem, CanNameType, CanReadComponentKey, HasDefIdType, HasSpanType,
};
use cargo_cgp_wiring_names::ConsumerTraitAsKey;
use cgp::prelude::*;

use crate::detect::wiring_name::{CanListNameSlots, HasNameSlotType, NameSlot};

/// The place in the wiring of the name at `span`, or `None` when it has none.
///
/// Postcondition: of several places, the first that is a key, a value, or a provider counts. When
/// each is inside a path, the last one does.
#[cgp_fn]
#[uses(CanListNameSlots)]
#[use_type(HasSpanType.Span, HasNameSlotType.{open NameSlot})]
pub fn name_slot_at(&self, span: Span) -> Option<NameSlot> {
    let mut inside = None;
    for slot in self.name_slots_at(span) {
        let NameSlot::Inside { .. } = slot else {
            return Some(slot);
        };
        inside = Some(slot);
    }
    inside
}

/// The name of the component whose consumer trait is `consumer_did`, or `None` when
/// `consumer_did` is no consumer trait.
#[cgp_fn(CanNameComponentOfConsumer)]
#[uses(CanFindProviderTrait, CanReadComponentKey, CanNameType)]
#[use_type(HasDefIdType.DefId)]
pub fn component_of_consumer(&self, consumer_did: DefId) -> Option<String> {
    let provider_trait = self.provider_trait_of(consumer_did)?;
    self.type_name(self.component_key_of(provider_trait)?)
}

/// The consumer trait written as a wiring key at `caret`, which an `E0782` there is about, or
/// `None` when the caret is on no key, or on one that names another trait or a type.
#[cgp_fn]
#[uses(NameSlotAt, CanNameComponentOfConsumer, CanNameItem)]
#[use_type(HasSpanType.Span, HasNameSlotType.{open NameSlot})]
pub fn classify_consumer_trait_as_key(&self, caret: Span) -> Option<ConsumerTraitAsKey> {
    let NameSlot::Key { key, .. } = self.name_slot_at(caret)? else {
        return None;
    };
    let consumer_did = key.trait_did?;
    let component = self.component_of_consumer(consumer_did)?;
    Some(ConsumerTraitAsKey {
        consumer: self.item_name(consumer_did),
        component,
    })
}
