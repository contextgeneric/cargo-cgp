//! Reshaping the name-resolution errors of a wiring entry or a provider header, from the driver's
//! `after_expansion` callback. The buffer is read and written under the output's lock, and the
//! planning, which runs compiler queries, runs with the lock released.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_buffer::BufEntry;
use cargo_cgp_emitter::{buffer_pass, record_unprovable_requirements};
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_rustc_diag::main_message_text;
use cargo_cgp_signals::unresolved_type_in_text;
use cargo_cgp_wiring_names::{
    HasNamesPlanType, NameAction, PlanUnresolvedNames, UnresolvedNameCandidate,
    UnresolvedNamesPlan, unresolved_module_type_in_text,
};
use cgp::prelude::*;
use rustc_errors::codes::E0425;
use rustc_span::Span;

use crate::apply_actions::ApplyNameActions;

/// Reshape the buffered name-resolution `E0425`s that a wiring entry or a provider header produced,
/// and record in the output the requirements that the entries with an unresolved key or value leave
/// unprovable. Call once name resolution is over. A panic in the planning leaves every diagnostic
/// as rustc wrote it.
#[cgp_fn]
#[uses(PlanUnresolvedNames, ApplyNameActions)]
#[use_type(
    HasSpanType.{Span = Span},
    HasNamesPlanType.{open UnresolvedNameCandidate, open NameAction, open UnresolvedNamesPlan},
)]
pub fn reshape_name_resolution_errors(&self) {
    buffer_pass(
        unresolved_names,
        |candidates| {
            let names: Vec<UnresolvedNameCandidate> = candidates
                .iter()
                .map(|(_, span, name, module)| UnresolvedNameCandidate {
                    span: *span,
                    name: name.clone(),
                    module: module.clone(),
                })
                .collect();
            let plan = self.plan_unresolved_names(&names);
            record_unprovable_requirements(plan.overflow_requirements);
            plan.actions
        },
        |buffer, candidates, actions| {
            let indices = candidates.iter().map(|(index, ..)| *index);
            self.apply_name_actions(buffer, indices.zip(actions).collect());
        },
    );
}

/// Each buffered `E0425` "cannot find type `name`", in this scope or in a module, as its buffer
/// index, primary span, name, and the module rustc looked in, in buffer order.
fn unresolved_names(buffer: &[BufEntry]) -> Vec<(usize, Span, String, Option<String>)> {
    buffer
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let BufEntry::Plain(diag) = entry else {
                return None;
            };
            if diag.code != Some(E0425) {
                return None;
            }
            let text = main_message_text(diag)?;
            let (name, module) = match unresolved_type_in_text(text) {
                Some(name) => (name, None),
                None => {
                    let (name, module) = unresolved_module_type_in_text(text)?;
                    (name, Some(module.to_owned()))
                }
            };
            Some((index, diag.span.primary_span()?, name.to_owned(), module))
        })
        .collect()
}
