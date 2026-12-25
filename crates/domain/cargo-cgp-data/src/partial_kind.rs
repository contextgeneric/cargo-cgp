//! Reading a partial value of the kind that an operation runs on.

use cargo_cgp_facts::HasTyType;
use cargo_cgp_partial::{CanReadPartial, HasPartialReadType, PartialKind, PartialRead};
use cgp::prelude::*;

/// What `ty` holds, when it is a builder.
#[cgp_fn(CanReadBuilder)]
#[uses(CanReadPartial)]
#[use_type(HasTyType.Ty, HasPartialReadType.{open PartialRead})]
pub fn read_builder(&self, ty: Ty) -> Option<PartialRead> {
    let partial: PartialRead = self.read_partial(ty)?;
    (partial.kind == PartialKind::Builder).then_some(partial)
}

/// What `ty` holds, when it is an extractor, one that borrows its enum included.
#[cgp_fn(CanReadExtractor)]
#[uses(CanReadPartial)]
#[use_type(HasTyType.Ty, HasPartialReadType.{open PartialRead})]
pub fn read_extractor(&self, ty: Ty) -> Option<PartialRead> {
    let partial: PartialRead = self.read_partial(ty)?;
    (partial.kind != PartialKind::Builder).then_some(partial)
}
