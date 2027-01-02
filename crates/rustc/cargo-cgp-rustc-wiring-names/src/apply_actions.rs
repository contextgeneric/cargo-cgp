//! Writing the planned wording of a wiring name into the buffered diagnostics.

use cargo_cgp_buffer::BufEntry;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_rustc_diag::{apply_reshape, push_suggestion, retain_suggestions, subdiag};
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cargo_cgp_wiring_names::{
    HasNamesPlanType, NameAction, UnresolvedWiringName, is_missing_type_parameter_help_text,
};
use cgp::prelude::*;
use rustc_errors::{DiagInner, DiagMessage, Style, Sublevel, Suggestions};
use rustc_span::Span;

/// Carry out each action on the diagnostic at its index in `buffer`, which is reworded in place or
/// removed. An index without an action keeps its diagnostic.
///
/// Precondition: the indices ascend, and the diagnostic at each is the one that its action was
/// planned for.
#[cgp_fn]
#[uses(CanHelpClass<UnresolvedWiringName>, CanPlanClass<UnresolvedWiringName>)]
#[use_type(
    HasSpanType.{Span = Span},
    HasReshapeType.{open Suggestion},
    HasNamesPlanType.{open NameAction},
)]
pub fn apply_name_actions(
    &self,
    buffer: &mut Vec<BufEntry>,
    actions: Vec<(usize, Option<Claim<NameAction>>)>,
) {
    let mut dropped = Vec::new();
    for (index, action) in actions {
        match action {
            // The candidates are unchanged, so the diagnostic's primary span is still the
            // name's span.
            Some(Claim::Take(NameAction::Reword(name))) => {
                let Some(BufEntry::Plain(diag)) = buffer.get_mut(index) else {
                    continue;
                };
                apply_reshape(
                    diag,
                    self.plan_class(&name),
                    self.class_helps(&name),
                    self.span_policy(&name),
                );
            }
            Some(Claim::Take(NameAction::Fix(name, fix))) => {
                let Some(BufEntry::Plain(diag)) = buffer.get_mut(index) else {
                    continue;
                };
                // The suggestion has what a help would name.
                apply_reshape(
                    diag,
                    self.plan_class(&name),
                    Vec::new(),
                    self.span_policy(&name),
                );
                push_suggestion(diag, fix.message, fix.parts, fix.machine_applicable);
            }
            Some(Claim::Take(NameAction::RewordHeader(name))) => {
                let Some(BufEntry::Plain(diag)) = buffer.get_mut(index) else {
                    continue;
                };
                let header = self.plan_class(&name).header;
                reword_header_keeping_advice(diag, header, self.class_helps(&name));
            }
            Some(Claim::Drop) => dropped.push(index),
            None => {}
        }
    }
    for index in dropped.into_iter().rev() {
        buffer.remove(index);
    }
}

/// Replace the header of `diag` with `header`, keeping the compiler's notes and suggestions except
/// the one to add a type parameter, which no wiring entry can take. The `helps` are added only when
/// nothing else is left that says how to fix the name.
fn reword_header_keeping_advice(diag: &mut DiagInner, header: String, helps: Vec<String>) {
    diag.messages = vec![(DiagMessage::Str(header.into()), Style::NoStyle)];
    retain_suggestions(
        diag,
        |suggestion| !matches!(&suggestion.msg, DiagMessage::Str(text) if is_missing_type_parameter_help_text(text)),
    );
    let has_suggestion = match &diag.suggestions {
        Suggestions::Enabled(suggestions) => !suggestions.is_empty(),
        Suggestions::Sealed(suggestions) => !suggestions.is_empty(),
        Suggestions::Disabled => false,
    };
    if !has_suggestion && diag.children.is_empty() {
        let helps = helps.into_iter();
        diag.children
            .extend(helps.map(|help| subdiag(Sublevel::Help, help)));
    }
}
