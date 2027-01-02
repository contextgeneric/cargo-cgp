//! The question of which type a requirement gives a field.

use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cgp::prelude::*;

/// Reading the type that an impl requires a field to have.
#[cgp_component(RequiredFieldTypeReader)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasTyType.Ty)]
pub trait CanReadRequiredFieldType {
    /// The type that the impl behind `parent` requires for the field of `bound`, one of its
    /// requirements, such as the `f64` of `HasField<Symbol!("height"), Value = f64>`.
    ///
    /// The impl is the one that matches `parent`, and one for a type of its own comes before one
    /// for a type parameter. A provider whose impl has the consumer trait in its header implements
    /// no provider trait, so the requirements of that impl count for it.
    ///
    /// `None` when there is no such impl, when the impl gives the field no type or leaves it open,
    /// and when the type holds a type parameter, an associated type, or a type that a call leaves
    /// open, since a program could not write it for the field. An obligation with a lifetime that a
    /// `for<'a>` around it introduces gives none either.
    fn required_field_type(&self, parent: TraitRef, bound: TraitRef) -> Option<Ty>;
}
