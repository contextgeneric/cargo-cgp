//! The name of a definition, as a fact.

use cargo_cgp_facts::{HasDefIdType, ItemNamer, ItemNamerComponent};
use cgp::prelude::*;
use rustc_span::def_id::DefId;

use crate::resolve::query::HasTcx;

/// Asks the compiler for the definition's name.
#[cgp_impl(new NameItemByDefId)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        self.tcx().item_name(item).to_string()
    }
}
