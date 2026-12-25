//! Tests for the place of a name in the wiring, and for a consumer trait written as a key.

use cargo_cgp_wiring_names::{
    ClassifyConsumerTraitAsKey as _, ConsumerTraitAsKey, EntryKey, NameSlot, NameSlotAt as _,
};

use crate::wiring_names::names_cx::{At, GREETER, NamesCx, key, program};

/// Where the name of each test is.
const NAME: At = At(10, "Missing");

/// A place inside a path of the context `impl_did`.
fn inside(impl_did: &'static str) -> NameSlot<NamesCx> {
    NameSlot::<NamesCx>::Inside {
        key: key(At(5, "@app.Missing"), None),
        impl_did,
        in_value: false,
        whole_segment: true,
    }
}

/// The place of a value of the context `impl_did`.
fn value(impl_did: &'static str) -> NameSlot<NamesCx> {
    NameSlot::<NamesCx>::Value {
        key: key(At(5, "GreeterComponent"), Some(GREETER.marker)),
        impl_did,
    }
}

// Property: the postcondition of `name_slot_at`.
#[test]
fn the_first_direct_place_counts_and_else_the_last_in_a_path() {
    let provider = NameSlot::<NamesCx>::CgpImplProvider;
    for (places, expected) in [
        (vec![], None),
        (vec![value("A"), value("B")], Some(value("A"))),
        (vec![inside("A"), inside("B")], Some(inside("B"))),
        (vec![inside("A"), value("B"), inside("C")], Some(value("B"))),
        (vec![inside("A"), provider, value("B")], Some(provider)),
    ] {
        let slots = places.iter().map(|&slot| (NAME, slot)).collect();
        let cx = NamesCx {
            slots,
            ..program(&[])
        };
        assert_eq!(cx.name_slot_at(NAME), expected, "{places:?}");
    }
}

// Property: only a key that names a consumer trait is reported, with the trait's component.
#[test]
fn a_consumer_trait_is_reported_as_a_key_alone() {
    let at_key = |trait_did| EntryKey::<NamesCx> {
        item: None,
        trait_did,
        span: NAME,
    };
    let as_key = |trait_did| NameSlot::<NamesCx>::Key {
        key: at_key(trait_did),
        impl_did: "Person",
    };
    let as_value = NameSlot::<NamesCx>::Value {
        key: at_key(Some(GREETER.consumer)),
        impl_did: "Person",
    };
    let mistake = ConsumerTraitAsKey {
        consumer: "CanGreet".to_owned(),
        component: "GreeterComponent".to_owned(),
    };
    for (slot, expected, why) in [
        (as_key(Some(GREETER.consumer)), Some(mistake), "a consumer"),
        (
            as_key(Some(GREETER.provider_trait)),
            None,
            "a provider trait",
        ),
        (as_key(Some("Display")), None, "an ordinary trait"),
        (as_key(None), None, "a key that names no trait"),
        (as_value, None, "a value"),
    ] {
        let cx = NamesCx {
            slots: vec![(NAME, slot)],
            ..program(&[GREETER])
        };
        assert_eq!(cx.classify_consumer_trait_as_key(NAME), expected, "{why}");
    }
    let empty = program(&[GREETER]);
    assert_eq!(empty.classify_consumer_trait_as_key(NAME), None, "no entry");
}
