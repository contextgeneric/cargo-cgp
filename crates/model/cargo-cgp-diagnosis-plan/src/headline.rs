//! The displayed headline of a resolved failure: its cause, after the class code.

use cargo_cgp_cause::{CanDescribeCause, CanGroupCause, Cause, Grouped};
use cargo_cgp_leaf::{Leaf, RealLeaf, Resolved, ResolvedClass};
use cgp::prelude::*;

use crate::failure_class::CanWordFailureClass;

/// The headline a resolved block displays, after its class `code`. One cause is stated as itself;
/// several causes of one kind on one owner are stated together ([`MergedCause::merged_cause`]);
/// causes too mixed to state at once fall back to the block's `class_sentence` with the count of
/// their distinct sentences, and the note lists each. The class sentence stays the block's
/// internal headline either way, the one the de-duplication ledger matches a declined re-report
/// on.
#[cgp_fn]
#[uses(MergedCause, DistinctSentences)]
pub fn cause_headline(
    &self,
    code: &str,
    class_sentence: &str,
    causes: &[Cause<RealLeaf>],
) -> String {
    match self.merged_cause(causes) {
        Some(cause) => format!("[{code}] {cause}"),
        None => {
            let count = self.distinct_sentences(causes).len();
            format!("[{code}] {class_sentence}: {count} root causes")
        }
    }
}

/// The sentence of each cause, in first-seen order, where causes with the same sentence give it
/// once. Such causes differ in a fact that the sentence leaves out, such as the context that raises
/// an error type, and a reader could not tell them apart.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>)]
fn distinct_sentences(&self, causes: &[Cause<RealLeaf>]) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::new();
    for cause in causes {
        let sentence = self.describe_cause(&cause.leaf);
        if !sentences.contains(&sentence) {
            sentences.push(sentence);
        }
    }
    sentences
}

/// One sentence stating every cause, when they can share one: a single cause, several with the
/// same sentence, or several of one kind on one owner (fields missing from one struct, wiring
/// missing from one context, entries missing from one provider's table, data traits one type
/// lacks, dispatched payloads or fieldless variants that lack one trait). A long list names its
/// first items and counts the rest, which the note lists in full.
///
/// Postcondition: causes with more than one sentence are stated in the first group, in the order of
/// the first cause, that all of them have and in which each has an item of its own. `None` for no
/// causes, and for causes without such a group.
#[cgp_fn]
#[uses(DistinctSentences, CanGroupCause<Leaf>)]
pub fn merged_cause(&self, causes: &[Cause<RealLeaf>]) -> Option<String> {
    if let [only] = &self.distinct_sentences(causes)[..] {
        return Some(only.clone());
    }
    match causes {
        [] => None,
        [first, ..] => self.shared_leads(&first.leaf).into_iter().find_map(
            |Grouped { group, word, .. }| {
                let mut items: Vec<String> = Vec::new();
                for cause in causes {
                    let leads = self.shared_leads(&cause.leaf);
                    let item = leads.into_iter().find(|lead| lead.group == group)?.item?;
                    // Causes that name one item twice, such as two variants holding one payload
                    // type, differ in what the item stands for, so they are not stated as one list.
                    if items.contains(&item) {
                        return None;
                    }
                    items.push(item);
                }
                Some(word(&group, &items))
            },
        ),
    }
}

/// The headline of a block that coalesces several resolved failures sharing a root cause: the
/// first member's class code, then the merged cause, or, for mixed causes, every member's class
/// sentence with the cause count.
#[cgp_fn]
#[uses(CauseHeadline, CanWordFailureClass<ResolvedClass>)]
pub fn coalesced_headline(&self, members: &[&Resolved], causes: &[Cause<RealLeaf>]) -> String {
    let code = members
        .first()
        .map(|first| self.class_code(&first.class))
        .unwrap_or_default();
    let clauses: Vec<String> = distinct_subjects(members)
        .iter()
        .map(|subject| self.class_sentence(&subject.class, &subject.into()))
        .collect();
    self.cause_headline(code, &joined_clauses(&clauses), causes)
}

/// One failure without causes for each distinct subject of `members`, in arrival order, each naming
/// every trait that its members fail to implement there.
fn distinct_subjects(members: &[&Resolved]) -> Vec<Resolved> {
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
    subjects
}

/// The clauses of a coalesced block's class sentence, as a list.
fn joined_clauses(clauses: &[String]) -> String {
    match clauses {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}
