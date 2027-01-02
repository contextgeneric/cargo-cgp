//! The questions of which fields a type declares, and of what gives a type its fields.

use cargo_cgp_facts::HasTyType;
use cgp::prelude::*;

/// Telling a struct that a named field can be added to.
#[cgp_component(NamedFieldsRecognizer)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeNamedFields {
    /// Whether `ty` is a struct whose declaration has braces, one without a field included. A tuple
    /// struct, a unit struct, an enum, a union, and a type without a declaration are none.
    fn has_named_fields(&self, ty: Ty) -> bool;
}

/// Finding a field in the declaration of a struct.
#[cgp_component(DeclaredFieldFinder)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanFindDeclaredField {
    /// Whether `ty` is a struct that declares a field named `name`. The position of a tuple
    /// struct's field is no name, and the fields of an enum's variant are not the enum's.
    fn declares_field(&self, ty: Ty, name: &str) -> bool;
}

/// Reading the type of a struct's field.
#[cgp_component(FieldTypeReader)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanReadFieldType {
    /// The type that the struct `ty` declares for its field `name`, or `None` when `ty` is no
    /// struct or declares no such field. The field of a tuple struct has its position for its name
    /// here, such as `0`.
    ///
    /// The type has the arguments of `ty` in place of the struct's parameters, and its lifetimes
    /// are erased. An associated type in it stays as the struct declares it.
    fn field_type(&self, ty: Ty, name: &str) -> Option<Ty>;
}

/// Reading what a type dereferences to.
#[cgp_component(DerefTargetReader)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanReadDerefTarget {
    /// The `Target` of the impl of `Deref` that is written for the type `ty` itself, with its
    /// lifetimes erased, or `None` when there is none.
    ///
    /// The lifetimes of `ty` do not count. An impl that is generic over a type or a constant gives
    /// no answer, although `ty` can implement `Deref` through it, as `Box<App>` does. An associated
    /// type stays as the impl writes it.
    fn deref_target(&self, ty: Ty) -> Option<Ty>;
}

/// Finding the struct that declares the fields of a value.
#[cgp_component(FieldOwnerFinder)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanFindFieldOwner {
    /// The struct that a value of the type `ty` builds, when `ty` is the builder that a derive of
    /// CGP's extensible data generates. Any other type is its own answer, the builder of a struct
    /// without fields included.
    ///
    /// A builder holds each field in a form of its own, so the struct is what names the field's
    /// type as the program wrote it.
    fn field_owner(&self, ty: Ty) -> Ty;
}

/// Naming the tag of a tuple struct's field.
#[cgp_component(TupleIndexNamer)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanNameTupleIndex {
    /// The tag that keys the field of the tuple struct `ty` at the position that `name` spells,
    /// such as `Index<0>` for `0`. `None` when `ty` is no tuple struct, and when `name` is no
    /// position of it as a program writes one, as `01` is not.
    fn tuple_index_tag(&self, ty: Ty, name: &str) -> Option<String>;
}
