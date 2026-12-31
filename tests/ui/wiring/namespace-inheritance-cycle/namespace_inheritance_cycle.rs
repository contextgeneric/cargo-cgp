//! Two namespaces that inherit from each other, which the pinned nightly accepts.
//!
//! Stable `rustc` rejects the cycle with an `E0275` overflow at each `cgp_namespace!` definition.
//! The pinned nightly uses the next-generation trait solver, which accepts it, so plain
//! `cargo check` and `cargo cgp check` both compile it clean there. That the tool reports nothing
//! here is a documented limitation: it checks only what that solver rejects. The fixture's
//! exit-status check fails if a later nightly makes the two commands disagree.
//!
//! CGP error class: namespace inheritance cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/namespace-inheritance-cycle.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

cgp_namespace! {
    new NamespaceA: NamespaceB {}
}

cgp_namespace! {
    new NamespaceB: NamespaceA {}
}

fn main() {}
