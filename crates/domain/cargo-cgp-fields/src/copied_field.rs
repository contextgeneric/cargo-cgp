//! Naming the causes that the read of a field by value states at its getter.

use cargo_cgp_facts::{
    CanDecodeSymbol, CanReadBorrowShape, CanRenderTy, HasObligationType, HasProjectionMismatchType,
    HasTraitRefType, HasTyType, ProjectionMismatch,
};
use cgp::prelude::*;

use crate::type_mismatch::CanNameFieldTypeMismatch;
use crate::{
    CanCheckClone, CanFindFieldOwner, CanReadCopiedType, CanReadFieldType, CanReadOwnedRead,
    CopiedFieldFix, CopiedFieldNotCopy, FieldTypeMismatch, HasOwnedReadType, OwnedGetter,
    OwnedRead,
};

/// The cause that the obligation `node` states itself, for a field that is read by a copy and whose
/// type is not `Copy`. The requirements of the getter's impl that do not hold are `failing`.
///
/// The obligation states the cause, and not the requirement below it, since that one can fail on a
/// part of the type. `Option<String>: Copy` fails on `String: Copy`, which names another type than
/// the field's.
///
/// Postcondition: `Some` exactly when `node` reads by a copy a field that its tag names, and
/// `failing` is the one requirement that a type is `Copy`, where that type is known. A field that
/// the getter cannot read fails another requirement as well, which has a cause of its own. The
/// cause names the struct that a builder builds in place of the builder.
///
/// Precondition: that of [`CanRenderTy`].
#[cgp_fn(CanNameCopiedField)]
#[uses(
    CanReadOwnedRead,
    CanDecodeSymbol,
    CanReadCopiedType,
    CanFindFieldOwner,
    CanRenderTy,
    CanReadBorrowShape,
    CanCheckClone
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasObligationType.Obligation,
    HasOwnedReadType.{open OwnedRead},
)]
pub fn copied_field_not_copy(
    &self,
    node: TraitRef,
    failing: &[Obligation],
) -> Option<CopiedFieldNotCopy> {
    let OwnedRead {
        getter,
        context,
        tag,
    } = self.owned_read(node)?;
    if getter != OwnedGetter::Copy {
        return None;
    }
    let field = self.decode_symbol(tag)?;
    let &[clause] = failing else {
        return None;
    };
    let field_ty = self.copied_type(clause)?;
    Some(CopiedFieldNotCopy {
        field,
        owner: self.render_ty(self.field_owner(context)),
        field_ty: self.render_ty(field_ty),
        fix: CopiedFieldFix {
            borrow: self.borrow_shape(field_ty),
            clone: self.is_clone(field_ty),
        },
    })
}

/// The cause that `mismatch` is, where the `Value` of a getter that reads a field by value is
/// another type than the argument's. The argument has the name of the field, so the field itself is
/// of another type.
///
/// Postcondition: `Some` exactly when the mismatch is on a getter that copies or clones a field
/// that its tag names, and the struct declares that field. The struct is the one that a builder
/// builds, where a builder is read.
///
/// Precondition: that of [`CanPrintTy`](cargo_cgp_facts::CanPrintTy).
#[cgp_fn(CanNameCopiedFieldMismatch)]
#[uses(
    CanReadOwnedRead,
    CanDecodeSymbol,
    CanFindFieldOwner,
    CanReadFieldType,
    CanNameFieldTypeMismatch
)]
#[use_type(
    HasTyType.Ty,
    HasProjectionMismatchType.{open ProjectionMismatch},
    HasOwnedReadType.{open OwnedRead},
)]
pub fn copied_field_type_mismatch(
    &self,
    mismatch: &ProjectionMismatch,
) -> Option<FieldTypeMismatch> {
    let read: OwnedRead = self.owned_read(mismatch.trait_ref)?;
    let name = self.decode_symbol(read.tag)?;
    let owner = self.field_owner(read.context);
    let actual: Ty = self.field_type(owner, &name)?;
    Some(self.field_type_mismatch(owner, name, Some(actual), mismatch.expected))
}
