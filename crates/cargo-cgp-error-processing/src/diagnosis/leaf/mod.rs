//! What a resolved check failure's dependency chain bottoms out on.
//!
//! These are the rustc-free leaf types the driver's typed resolver produces and the
//! [wording](super::wording) turns into diagnostic text. They carry only owned `String`s, no
//! compiler handles, so they outlive the inference contexts the driver reads them from and are
//! exercised by plain unit tests. Each variant of [`Leaf`] holds a struct of the same name, from
//! the crate of its domain under `crates/domain/`, or in the module of its domain here: `fields`,
//! `bounds`, `data`, `dispatch`, and `errors`. Each domain has an enum of its own causes, which
//! widens into [`Leaf`].
//!
//! The shape of an ordinary bound is decided here too, over facts the driver reads, and so are the
//! owner of a dispatched variant's associated type and a source error's error-kind fixes.

mod bound_leaf_shape;
mod bounds;
mod data;
mod dispatch;
mod dispatch_owner;
mod error_kind_fix;
mod errors;
mod field_issue;
mod fields;
mod fixes;
mod real_leaf;
mod variants;

pub use bound_leaf_shape::*;
pub use bounds::*;
pub use data::*;
pub use dispatch::*;
pub use dispatch_owner::*;
pub use error_kind_fix::*;
pub use errors::*;
pub use field_issue::*;
pub use fields::*;
pub use fixes::*;
pub use real_leaf::*;
pub use variants::*;
