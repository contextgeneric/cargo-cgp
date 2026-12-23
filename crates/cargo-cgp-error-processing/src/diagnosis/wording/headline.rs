//! The displayed headline of a resolved failure: its cause, after the class code.

use cgp::prelude::*;

use crate::diagnosis::cause::CanDescribeCause;
use crate::diagnosis::leaf::{
    DataTraitUnimplemented, Field, FieldIssue, FieldlessVariant, Leaf, MissingDispatchEntry,
    MissingRedirectWiring, MissingWiring, PayloadWithoutTrait, RealLeaf,
};
use crate::diagnosis::resolved::{Cause, Resolved};
use crate::diagnosis::wording::{
    Grouped, class_code, class_sentence, data_trait_lead, fieldless_variant_lead,
    missing_entry_lead, missing_field_lead, missing_wiring_lead, payload_lead,
};

/// The headline a resolved block displays, after its class `code`. One cause is stated as itself;
/// several causes of one kind on one owner are stated together ([`MergedCause::merged_cause`]);
/// causes too mixed to state at once fall back to the block's `class_sentence` with their count,
/// and the note lists each. The class sentence stays the block's internal headline either way, the
/// one the de-duplication ledger matches a declined re-report on.
#[cgp_fn]
#[uses(MergedCause)]
pub fn cause_headline(
    &self,
    code: &str,
    class_sentence: &str,
    causes: &[Cause<RealLeaf>],
) -> String {
    match self.merged_cause(causes) {
        Some(cause) => format!("[{code}] {cause}"),
        None => format!("[{code}] {class_sentence}: {} root causes", causes.len()),
    }
}

/// One sentence stating every cause, when they can share one: a single cause, or several of one
/// kind on one owner (fields missing from one struct, wiring missing from one context, entries
/// missing from one provider's table, data traits one type lacks, dispatched payloads or fieldless
/// variants that lack one trait). A long list names its first items and counts the rest, which the
/// note lists in full. `None` for no causes, a mix, or causes that would name one item twice.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>)]
pub fn merged_cause(&self, causes: &[Cause<RealLeaf>]) -> Option<String> {
    match causes {
        [] => None,
        [only] => Some(self.describe_cause(&only.leaf)),
        [first, ..] => {
            let Grouped { group, word, .. } = shared_lead(&first.leaf)?;
            let mut items: Vec<String> = Vec::new();
            for cause in causes {
                let lead = shared_lead(&cause.leaf)?;
                let item = lead.item?;
                // Causes that name one item twice, such as two variants holding one payload type,
                // differ in what the item stands for, so they are not stated as one list.
                if lead.group != group || items.contains(&item) {
                    return None;
                }
                items.push(item);
            }
            Some(word(&group, &items))
        }
    }
}

/// The label on each failing site of a coalesced block after the first, which is the block's caret.
/// An editor publishes one diagnostic per primary span, so the other sites ride as labelled
/// secondary spans and the block stays one diagnostic.
pub const COALESCED_SITE_LABEL: &str = "also required here";

/// The headline of a block that coalesces several resolved failures sharing a root cause: the
/// first member's class code, then the merged cause, or, for mixed causes, every member's class
/// sentence with the cause count.
#[cgp_fn]
#[uses(CauseHeadline)]
pub fn coalesced_headline(&self, members: &[&Resolved], causes: &[Cause<RealLeaf>]) -> String {
    let code = members
        .first()
        .map(|first| class_code(first))
        .unwrap_or_default();
    self.cause_headline(code, &coalesced_class_sentence(members), causes)
}

/// The class sentence of a coalesced block: one clause per distinct subject, in arrival order,
/// each naming every trait its members fail to implement there.
fn coalesced_class_sentence(members: &[&Resolved]) -> String {
    let mut subjects: Vec<Resolved> = Vec::new();
    for member in members {
        let same_subject = |subject: &&mut Resolved| {
            subject.context == member.context
                && subject.subject_is_context == member.subject_is_context
                && subject.class == member.class
        };
        match subjects.iter_mut().find(|subject| same_subject(subject)) {
            Some(subject) => {
                for consumer in &member.consumers {
                    if !subject.consumers.contains(consumer) {
                        subject.consumers.push(consumer.clone());
                    }
                }
            }
            None => subjects.push(Resolved {
                causes: Default::default(),
                ..(*member).clone()
            }),
        }
    }
    let clauses: Vec<String> = subjects.iter().map(class_sentence).collect();
    match clauses.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

/// The group in which a headline states this cause together with others, or `None` for a cause that
/// is never stated together with another. Each such group has an item, since a merged headline
/// lists what its causes add.
pub fn shared_lead(leaf: &Leaf) -> Option<Grouped> {
    match leaf {
        Leaf::Field(Field {
            name,
            owner,
            issue: FieldIssue::Missing,
            ..
        }) => Some(missing_field_lead(owner, name)),
        Leaf::MissingWiring(MissingWiring {
            component, owner, ..
        }) => Some(missing_wiring_lead(owner, component)),
        Leaf::MissingRedirectWiring(MissingRedirectWiring { path, context, .. }) => {
            Some(missing_wiring_lead(context, path))
        }
        Leaf::MissingDispatchEntry(MissingDispatchEntry { key, table }) => {
            Some(missing_entry_lead(table, key))
        }
        Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner, trait_name, ..
        }) => Some(data_trait_lead(owner, trait_name)),
        Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
            payload,
            trait_name,
            ..
        }) => Some(payload_lead(trait_name, payload)),
        Leaf::FieldlessVariant(FieldlessVariant {
            variant,
            trait_name,
            ..
        }) => Some(fieldless_variant_lead(trait_name, variant)),
        _ => None,
    }
}
