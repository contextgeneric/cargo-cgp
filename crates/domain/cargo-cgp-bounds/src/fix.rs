//! The facts that causes in a bound carry for their `help`s alone, which are not part of a cause's
//! identity.

use cargo_cgp_partial::PartialValue;

/// What a `UseDyn<Tag>` component needs where its field's value lacks the generated dyn trait.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BoundHint {
    /// The field that `Tag` names holds a value that dereferences to a trait object other than the
    /// generated dyn trait's, such as the consumer trait's object.
    DynField {
        /// The field `Tag` names, e.g. `greeter`.
        field: String,
        /// The generated dyn trait with its context, e.g. `DynGreeter<App>`.
        dyn_trait: String,
        /// The component's consumer trait, e.g. `CanGreet`.
        consumer: String,
    },
    /// The context is a partial value of extensible data. A field's trait object is over the
    /// struct, never over its builder, so dyn providers are not supported on a partial context.
    DynOnPartial {
        /// The partial value the component is called on.
        context: PartialValue,
    },
}

/// What gives the associated type of a dispatched variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DispatchMismatchOwner {
    /// The provider the context wires for the variant's payload, under `#[derive_dispatch]`.
    Provider,
    /// The payload's own impl of the trait, under `#[cgp_auto_dispatch]`.
    PayloadImpl,
}
