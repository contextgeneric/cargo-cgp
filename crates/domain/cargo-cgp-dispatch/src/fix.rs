//! The facts that causes in the payload of a dispatched variant carry for their `help`s alone,
//! which are not part of a cause's identity.

/// What a `help` names for a [`PayloadWithoutTrait`](crate::PayloadWithoutTrait). It is carried for
/// the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct PayloadFix {
    /// Whether the payload is a type of the checked crate or an object of one of its traits, also
    /// behind a reference and inside `Box` or `Pin`, so an impl of the trait for it does not
    /// conflict with the macro's blanket impl.
    pub local: bool,
}
