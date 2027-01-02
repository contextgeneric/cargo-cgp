//! The composition of a type-level list of handlers.

use std::marker::PhantomData;

/// The provider that tries each provider of a type-level list in order, for a component whose
/// method returns an `Option` of a [`Claim`](crate::Claim).
///
/// The crate that defines such a component writes its two impls: `FirstTake<Nil>` claims nothing,
/// and `FirstTake<Cons<Head, Tail>>` asks `Head`, then `FirstTake<Tail>` when `Head` claims
/// nothing.
///
/// Property: for all lists, the method returns the first claim in the order of the list, and asks
///   no provider after the one that claims.
pub struct FirstTake<Providers>(pub PhantomData<Providers>);
