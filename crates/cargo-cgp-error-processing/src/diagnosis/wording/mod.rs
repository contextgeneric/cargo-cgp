//! Wording a resolved check failure as diagnostic text.
//!
//! These are the pure `Resolved`-to-`String` builders the emitter's plan is composed from:
//! [`header`] words the class headline, [`headline`] the displayed headline that states the cause,
//! and [`note`] the `root cause:` note bodies over their dependency chains. [`help`] merges the
//! helps of the causes by their group, and [`signature`] is the span-independent key that
//! identifies one wiring failure across its many re-reports. [`grouped`] holds what the causes of
//! one group share, [`help_groups`] the groups of helps, and [`headline_groups`] those of
//! headlines. A builder that states a cause or a class runs on a context, which it asks for the
//! cause's sentence and helps, or the class's sentence and code. Each reads the rustc-free
//! [`Resolved`](super::Resolved) model, so it is unit-tested without a compiler; the
//! [plan](super::plan) module composes them into the whole
//! [`DiagnosisPlan`](super::DiagnosisPlan).

mod grouped;
mod header;
mod headline;
mod headline_groups;
mod help;
mod help_groups;
mod mismatch_leaf;
mod note;
mod quoted_list;
mod required_type;
mod signature;
mod typeable_key;

pub use grouped::*;
pub use header::*;
pub use headline::*;
pub use headline_groups::*;
pub use help::*;
pub use help_groups::*;
pub use mismatch_leaf::*;
pub use note::*;
pub use quoted_list::*;
pub use required_type::*;
pub use signature::*;
pub use typeable_key::*;
