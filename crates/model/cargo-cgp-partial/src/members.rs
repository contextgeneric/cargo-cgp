//! The fields or variants of a partial value, with the state of each.

use crate::{PartialKind, PartialValue};

/// The state a presence marker records for one field or variant of a partial value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    /// `IsPresent`: a builder holds the field, or an extractor may still yield the variant.
    Present,
    /// `IsNothing`: a builder does not hold the field yet.
    Nothing,
    /// `IsVoid`: an extractor has ruled the variant out.
    Void,
    /// `IsOptional`: an optional builder holds the field as an `Option`.
    Optional,
    /// A marker of the program's own, or a generic parameter.
    Other,
}

/// The fields or variants of a partial value, each with the state that its marker records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartialMembers(pub Vec<(String, Marker)>);

impl PartialMembers {
    /// The members whose marker is `marker`, in declaration order.
    pub fn with_marker(&self, marker: Marker) -> Vec<String> {
        self.0
            .iter()
            .filter(|(_, member)| *member == marker)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// The marker of the member named `name`, or `None` when the target has no such member.
    pub fn marker_of(&self, name: &str) -> Option<Marker> {
        self.0
            .iter()
            .find(|(member, _)| member == name)
            .map(|&(_, marker)| marker)
    }

    /// The partial value of `kind` with these members, over the struct or enum that prints as
    /// `target`, in the form that a chain names it by.
    pub fn value(&self, kind: PartialKind, target: String) -> PartialValue {
        let marked = match kind {
            PartialKind::Builder => Marker::Present,
            _ => Marker::Void,
        };
        PartialValue {
            kind,
            target,
            marked: self.with_marker(marked),
            optional: match kind {
                PartialKind::Builder => self.with_marker(Marker::Optional),
                _ => Vec::new(),
            },
        }
    }
}
