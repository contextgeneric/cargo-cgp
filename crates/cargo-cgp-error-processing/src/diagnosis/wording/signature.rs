//! The span-independent signature that identifies one wiring failure across its re-reports.

use cgp::prelude::*;

use crate::diagnosis::cause::CanDescribeCause;
use crate::diagnosis::leaf::Leaf;
use crate::diagnosis::resolved::Resolved;

/// A span-independent signature identifying *the same wiring failure* across the several
/// diagnostics one mistake produces, built from the context, the failing consumer traits, and each
/// leaf's sentence. It is textual because the de-duplication ledger keeps all its keys in
/// one set of strings.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/merging.md`.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>)]
pub fn cause_signature(&self, resolved: &Resolved) -> String {
    let mut consumers = resolved.consumers.clone();
    consumers.sort();
    let mut sentences: Vec<String> = resolved
        .causes
        .iter()
        .map(|cause| self.describe_cause(&cause.leaf))
        .collect();
    sentences.sort();
    // `\u{1f}` (unit separator) and `\u{1e}` (record separator) cannot occur in a type or trait
    // name, so joining on them makes the signature unambiguous without escaping.
    format!(
        "{}\u{1f}{}\u{1f}{}",
        consumers.join("\u{1e}"),
        resolved.context,
        sentences.join("\u{1e}")
    )
}
