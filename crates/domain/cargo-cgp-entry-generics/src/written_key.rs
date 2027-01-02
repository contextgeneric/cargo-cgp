//! The text of a key that a program wrote.

use cargo_cgp_wiring_key::WiringKey;

/// The text of `key` where it is a path, a component, or a type, or `None` where the entry covers
/// every key, which a message on one entry cannot name.
pub fn written_key(key: WiringKey) -> Option<String> {
    match key {
        WiringKey::Path(text) | WiringKey::Component(text) | WiringKey::Type(text) => Some(text),
        WiringKey::Blanket(_) => None,
    }
}
