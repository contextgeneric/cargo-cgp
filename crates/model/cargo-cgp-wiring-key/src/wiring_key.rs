//! The key of a wiring entry.

/// One key of a `delegate_components!` entry, rendered in the surface form the programmer wrote it.
/// The variant follows from the type of the key and from the impl that the entry generates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WiringKey {
    /// A bare component marker, e.g. `GreeterComponent`.
    Component(String),
    /// An ordinary type used as a wiring key, e.g. the `String` of a per-type default or the
    /// `u64` of a dispatch table: a key that names no component. A parameter keeps its name, as in
    /// `Vec<T>`.
    Type(String),
    /// An `@`-path key, in bare surface notation as its entry wrote it (`@a.b`,
    /// `@ComputerComponent.Code.u64`): a generic segment keeps its parameter name, and the
    /// wildcard tail the macros append is left out.
    Path(String),
    /// A blanket forwarding that covers *every* key, tagged by the namespace or table trait
    /// that keys it (e.g. `DefaultNamespace`): the shape a `namespace …;` join or a bare-key
    /// `for` loop lowers to.
    Blanket(String),
}
