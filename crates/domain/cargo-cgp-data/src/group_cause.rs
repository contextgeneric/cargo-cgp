//! Stating the causes in extensible data together.

use cargo_cgp_cause::{CauseGrouper, CauseGrouperComponent, Grouped};
use cgp::prelude::*;

use crate::DataTraitUnimplemented;
use crate::groups::data_trait_lead;

/// States a data trait that a type lacks with the others that it lacks.
#[cgp_impl(new GroupDataTraitUnimplemented)]
impl CauseGrouper<DataTraitUnimplemented> {
    fn shared_leads(&self, cause: &DataTraitUnimplemented) -> Vec<Grouped> {
        vec![data_trait_lead(&cause.owner, &cause.trait_name)]
    }
}
