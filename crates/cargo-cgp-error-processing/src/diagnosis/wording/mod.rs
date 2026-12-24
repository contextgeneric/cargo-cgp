//! Wording a resolved check failure as diagnostic text.
//!
//! These are the pure `Resolved`-to-`String` builders the emitter's plan is composed from:
//! [`header`] words the class headline, [`headline`] the displayed headline that states the cause,
//! and [`note`] the `root cause:` note bodies over their dependency chains. [`signature`] is the
//! span-independent key that identifies one wiring failure across its many re-reports. A builder
//! that states a cause or a class runs on a context, which it asks for the cause's sentence and
//! helps, or the class's sentence and code. Each reads the rustc-free
//! [`Resolved`](cargo_cgp_leaf::Resolved) model, so it is unit-tested without a compiler; the
//! [plan](super::plan) module composes them into the whole [`DiagnosisPlan`](super::DiagnosisPlan).

mod header;
mod headline;
mod mismatch_leaf;
mod note;
mod signature;

pub use header::*;
pub use headline::*;
pub use mismatch_leaf::*;
pub use note::*;
pub use signature::*;
