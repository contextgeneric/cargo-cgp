//! Causes in a bound: an ordinary one that fails, one that a type parameter lacks, or an associated
//! type that is another type than the required one or that misses a bound.

use cgp::prelude::*;

use crate::{BoundHint, DispatchMismatchOwner};

/// A cause in a bound. Each variant has the name of its struct, as in the enum that holds every
/// domain's causes, so this one widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum BoundLeaf {
    /// A type parameter without the bound that a call needs.
    UnboundedParameter(UnboundedParameter),
    /// An associated type that is another type than the required one.
    AssocTypeMismatch(AssocTypeMismatch),
    /// An abstract type that is bound to a type without a bound that it asks for.
    AbstractTypeBound(AbstractTypeBound),
    /// Any other terminal unmet bound.
    Bound(Bound),
}

/// A consumer-trait method called on a value of a generic item's type parameter that the item
/// does not bound by the consumer trait: the method exists only where the parameter has the
/// bound, so the call needs it, and the fix is the bound, not wiring.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnboundedParameter {
    /// The type parameter, e.g. `Context`.
    pub param: String,
    /// The consumer trait whose method the call names, e.g. `CanGreet`.
    pub trait_name: String,
    /// The generic item that declares the parameter, e.g. `run`.
    pub item: String,
    /// The bound that the item has to declare, e.g. `Context: CanGreet`, or `None` where the item
    /// cannot write it as it stands, since the parameter is an `impl Trait` or the trait has
    /// another name there.
    pub bound: Option<String>,
}

/// An associated type the wiring projects through that carries a different type from the one a
/// provider requires. As for a field of the wrong type, the trait bound itself holds and only the
/// `<owner as Trait>::Assoc == expected` projection fails; unlike it, the projection names no
/// field, though it can be the `Value` of `HasField` for a tag of the program's own. The archetype
/// is a CGP [abstract
/// type](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/concepts/abstract-types.md):
/// the context binds `HasErrorType::Error` to one concrete type by wiring
/// `ErrorTypeProviderComponent` to `UseType<T>`, while a provider pins it to another with the
/// `#[use_type(HasErrorType.{Error = AppError})]` equality form. The emitter words this as a
/// `[CGP-E005]` main message of its own.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct AssocTypeMismatch {
    /// The associated type's name, e.g. `Error`.
    pub assoc: String,
    /// The trait that declares it, e.g. `HasErrorType`, or with its arguments where they tell two
    /// such causes apart, e.g. `HasField<Volume>`.
    pub trait_name: String,
    /// The type the projection is taken on: the context for an abstract type, e.g. `App`.
    pub owner: String,
    /// The type the wiring requires, taken from the failing projection's right-hand side, e.g.
    /// `AppError`.
    pub expected: String,
    /// What `expected` normalizes to, when normalizing changes it and reduces to a concrete type:
    /// `Some("Tx<Postgres>")` for `Tx<<App as HasDbType>::Db>`, and `None` for an `expected` that
    /// is already concrete or does not reduce. A pin whose right-hand side projects through another
    /// abstract type (the `{HashedPassword = Password}` unification form, or
    /// `{Transaction = Tx<Db>}`) produces exactly such a requirement, and naming only the
    /// projection would say where it comes from without saying what it resolves to. A field of the
    /// wrong type carries the same two forms.
    pub expected_normalized: Option<String>,
    /// The type the owner actually supplies, read by normalizing the projection, e.g. `String`.
    pub actual: String,
    /// The component marker a context wires to choose this type (`ErrorTypeProviderComponent`),
    /// present only when the trait is a CGP abstract-type component: a consumer trait with one
    /// associated type whose provider carries the `UseType` blanket `#[cgp_type]` generates. It
    /// selects the `abstract type` wording over the plain `associated type` one; `None` for an
    /// ordinary trait's associated type.
    pub component: Option<String>,
    /// What gives the type when the projection sits below a dispatch walk's step, for the `help`
    /// that every variant takes the first variant's type. It is not part of the leaf's identity.
    pub dispatch: Option<DispatchMismatchOwner>,
}

/// An abstract type that the context binds to a type without one of the bounds that the trait of
/// the abstract type asks for, such as `String` for `type Scalar: Copy`. The compiler names that
/// type and the bound alone, and neither the abstract type nor the context. Each bound that the
/// type misses is a cause of its own. The emitter words a cause that stands alone as a `[CGP-E006]`
/// main message.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AbstractTypeBound {
    /// The abstract type's name, e.g. `Scalar`.
    pub name: String,
    /// The trait that declares it, with the arguments of the failing lookup, e.g. `HasScalarType`
    /// or `HasLabelType<u32>`.
    pub trait_name: String,
    /// The context that binds the type, e.g. `App`.
    pub context: String,
    /// The type that the context binds it to, e.g. `String`.
    pub ty: String,
    /// The bound that the type misses, e.g. `Copy` or `From<f64>`.
    pub required: String,
    /// Whether `ty` is the key of the abstract type itself. A statement `type Scalar = Scalar;`
    /// gives that, where only the key's short name is in scope.
    pub is_own_key: bool,
}

/// Any other terminal unmet bound: an ordinary trait bound such as `f64: Eq`, or a trait
/// bound the walk cannot descend further. The emitter keeps rustc's own header for these and
/// only replaces the sub-notes with the dependency tree.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct Bound {
    /// The bound restated as `self: Trait`, e.g. `f64: std::cmp::Eq`, for the note lead and
    /// for de-duplicating a leaf reached by several paths.
    pub summary: String,
    /// What the `help` names for a bound a `UseDyn` component puts on its field's value. It is not
    /// part of the leaf's identity.
    pub fix: Option<BoundHint>,
}
