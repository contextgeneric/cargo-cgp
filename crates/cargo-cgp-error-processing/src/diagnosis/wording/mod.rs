//! Wording a resolved check failure as diagnostic text.
//!
//! These are the pure `Resolved`-to-`String` builders the emitter's plan is composed from:
//! [`header`] words the class headline, [`headline`] the displayed headline that states the cause,
//! [`lead`] the phrases that the sentences of the causes are built from, [`note`] the `root cause:`
//! note bodies over their dependency chains, [`help`] the fixes each cause calls for, chosen in
//! [`fixes`] and merged by their group, and [`signature`] the span-independent key that identifies
//! one wiring failure across its many re-reports. [`grouped`] holds what the causes of one group
//! share, [`help_groups`] the groups of helps, and [`headline_groups`] those of headlines. A
//! builder that states a cause runs on a context, which it asks for the cause's sentence. Each
//! reads the rustc-free [`Resolved`](super::Resolved) model, so it is unit-tested without a
//! compiler; the [plan](super::plan) module composes them into the whole
//! [`DiagnosisPlan`](super::DiagnosisPlan).

mod fixes;
mod grouped;
mod header;
mod headline;
mod headline_groups;
mod help;
mod help_groups;
mod lead;
mod mismatch_leaf;
mod note;
mod quoted_list;
mod required_type;
mod signature;

pub use fixes::*;
pub use grouped::*;
pub use header::*;
pub use headline::*;
pub use headline_groups::*;
pub use help::*;
pub use help_groups::*;
pub use lead::*;
pub use mismatch_leaf::*;
pub use note::*;
pub use quoted_list::*;
pub use required_type::*;
pub use signature::*;
