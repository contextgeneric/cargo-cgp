//! The one block a group of failures sharing a root cause is emitted as.

use cargo_cgp_cause::{
    CanHelpCause, CanMergeCauses, Causes, ChainNode, HasChainTypes, HasLeafType, merge_helps,
};
use cargo_cgp_diagnosis_plan::{CoalescedHeadline, PendingNote, RenderNote};
use cargo_cgp_leaf::{Leaf, Resolved, coalesce_underived_fields, without_explained_reads};
use cargo_cgp_rustc_diag::{PostprocessDiag, merged_span, subdiag};
use cargo_cgp_text_pass::Origin;
use cgp::prelude::*;
use rustc_errors::{DiagInner, DiagMessage, Style, Sublevel, Suggestions};

use crate::ChainNodeSet;

/// Build the one merged block for a coalesced group of several failures sharing a root cause: a
/// headline stating the cause once ([`CoalescedHeadline::coalesced_headline`]), the first failing
/// site in the source as its caret and every other site as a labelled secondary span
/// ([`merged_span`]), and one root-cause note built by folding *every* member's causes into a
/// single dependency graph, so a chain that runs through another collapses into it, independent
/// chains to the shared cause render side by side, and no member's chain is dropped. Where a
/// member's lookup grows, one more note says so for the first of them. The headline takes the class
/// code of the member written first in the source.
#[cgp_fn]
#[uses(CoalescedHeadline, RenderNote, CanHelpCause<Leaf>, PostprocessDiag)]
#[use_type(HasLeafType.{Leaf = Leaf}, HasChainTypes.{open ChainNode}, CanMergeCauses.{open Causes})]
pub fn merged_diag(
    &self,
    resolveds: &[&Resolved],
    diags: &[&DiagInner],
    seen: &mut ChainNodeSet,
) -> DiagInner {
    // Every cause across the coalesced consumers. The dependency graph then merges what they
    // share: a consumer whose chain runs through another collapses into it, while independent
    // chains to one cause render side by side, so no chain is dropped and every consumer appears.
    // These members were grouped precisely *because* they share a cause, so each carries its own
    // copy; `union_causes` folds those copies back into one cause holding every path: the
    // one-cause-per-distinct-leaf invariant the wording below assumes, kept by construction.
    let causes = self.union_causes(resolveds.iter().map(|resolved| resolved.causes.clone()));
    let causes = coalesce_underived_fields(&without_explained_reads(&causes));
    let headline = self.coalesced_headline(resolveds, &causes);
    // The fixes follow the note that explains them, as they do in a block of its own.
    let helps = merge_helps(causes.iter().map(|cause| self.cause_helps(&cause.leaf)));
    let note = PendingNote {
        causes,
        header_leaf: None,
        growing: resolveds.iter().find_map(|member| member.growing.clone()),
    };
    let mut children: Vec<_> = self
        .render_note(&note, seen)
        .into_iter()
        .map(|note| subdiag(Sublevel::Note, note))
        .collect();
    children.extend(helps.into_iter().map(|help| subdiag(Sublevel::Help, help)));

    let mut diag = diags[0].clone();
    diag.messages = vec![(DiagMessage::Str(headline.into()), Style::NoStyle)];
    diag.span = merged_span(diags);
    diag.children = children;
    diag.suggestions = Suggestions::Enabled(Vec::new());
    // The header, notes, and helps are freshly built, so post-process them (strip the module
    // qualifiers that tell no two items apart, resugar `Symbol!`) as the streaming path does for a
    // rewritten diagnostic.
    self.postprocess_diag(&mut diag, Origin::Rewritten);
    diag
}
