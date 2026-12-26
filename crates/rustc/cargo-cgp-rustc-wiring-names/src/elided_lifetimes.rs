//! Reshaping the errors on a provider header whose derived key leaves out its lifetimes, from the
//! driver's `after_expansion` callback.
//!
//! Name resolution reports a path without its lifetimes, so the error comes before any stage could
//! ask the compiler about the header.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_buffer::BufEntry;
use cargo_cgp_emitter::{buffer_pass, record_early_headers};
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_wiring_names::{ElidedLifetimesPlan, HasLifetimesPlanType, PlanElidedLifetimes};
use cgp::prelude::*;
use rustc_errors::codes::E0726;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::apply_actions::ApplyNameActions;

/// Reshape the buffered `E0726`s on a provider header whose derived key takes lifetimes, and record
/// in the output the headers that they report. Call once name resolution is over. A panic in the
/// planning leaves every diagnostic as rustc wrote it.
#[cgp_fn]
#[uses(PlanElidedLifetimes, ApplyNameActions)]
#[use_type(
    HasSpanType.{Span = Span},
    HasDefIdType.{DefId = DefId},
    HasLifetimesPlanType.{open ElidedLifetimesPlan},
)]
pub fn reshape_elided_lifetimes(&self) {
    let mut reported = Vec::new();
    buffer_pass(
        elided_lifetimes,
        |errors| {
            let places: Vec<Span> = errors.iter().map(|(_, place)| *place).collect();
            self.plan_elided_lifetimes(&places)
        },
        |buffer, errors, plan| {
            let indices = errors.iter().map(|(index, _)| *index);
            self.apply_name_actions(buffer, indices.zip(plan.actions).collect());
            reported = plan.reported_headers;
        },
    );
    record_early_headers(reported);
}

/// Each buffered `E0726` "implicit elided lifetime not allowed here", as its buffer index and
/// primary span, in buffer order.
fn elided_lifetimes(buffer: &[BufEntry]) -> Vec<(usize, Span)> {
    buffer
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| match entry {
            BufEntry::Plain(diag) if diag.code == Some(E0726) => {
                Some((index, diag.span.primary_span()?))
            }
            _ => None,
        })
        .collect()
}
