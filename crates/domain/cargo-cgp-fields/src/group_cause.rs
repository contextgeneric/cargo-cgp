//! Stating the causes in a struct's field together.

use cargo_cgp_cause::{CauseGrouper, CauseGrouperComponent, Grouped};
use cgp::prelude::*;

use crate::groups::missing_field_lead;
use crate::{Field, FieldIssue};

/// States a field that its struct lacks with the others that it lacks. A field that only lacks its
/// derive is stated alone, and so is one of a struct of another crate.
#[cgp_impl(new GroupField)]
impl CauseGrouper<Field> {
    fn shared_lead(&self, cause: &Field) -> Option<Grouped> {
        match cause.issue {
            FieldIssue::Missing => Some(missing_field_lead(&cause.owner, &cause.name)),
            FieldIssue::Present
            | FieldIssue::PresentViaDeref { .. }
            | FieldIssue::Foreign { .. } => None,
        }
    }
}
