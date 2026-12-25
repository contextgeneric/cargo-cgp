//! Classifying the terminal leaf a dependency chain bottoms out on.
//!
//! Once the [walk](crate::resolve::walk) reaches a terminal predicate, this module turns it into
//! the rustc-free [`Leaf`](cargo_cgp_leaf::Leaf) the emitter words. `leaf` lists the cases of the
//! domains in the order in which they are asked. One of them drops a terminal that is a routing
//! dead-end rather than a root cause.
//!
//! The crates of missing wiring, of provider problems, of fields, of extensible data, of dispatched
//! payloads, of source errors, and of unmet bounds decide their own leaves, and ask the compiler's
//! context for what they need. `dispatch_payload` reads a bound below a dispatch walk, and the
//! payload that it is on, and `error_kind` a raiser's bound on its source. `field` reads the struct
//! that a `HasField` bound lands on, and what it dereferences to, and `copied_field` the getter of
//! an owned `#[implicit]` argument. `data` reads a bound on an extensible-data trait, and the calls
//! that a program could make in its place. `reportable` reads a lookup in a delegation table, with
//! the shapes that tell a missing entry from a dead-end, `known` a provider obligation that is
//! known well enough to confirm a fix against, and `namespace_lookup` a bound that looks a key up
//! in a namespace. `printed_bound` prints an ordinary bound. `fact_wiring` wires these answers on
//! the context. The fix facts a leaf's `help` names are read in `fix`. The compiler queries these
//! share with the walk and the readers of the other classes, such as the type an owner supplies for
//! a projected associated type, live in the [query layer](crate::resolve::query).

mod copied_field;
mod data;
mod dispatch_payload;
mod error_kind;
mod fact_wiring;
mod field;
mod fix;
mod known;
mod leaf;
mod namespace_lookup;
mod printed_bound;
mod reportable;

pub use copied_field::*;
pub use data::*;
pub use dispatch_payload::*;
pub use error_kind::*;
pub use field::*;
pub use fix::*;
pub use known::*;
pub use namespace_lookup::*;
pub use printed_bound::*;
pub use reportable::*;
