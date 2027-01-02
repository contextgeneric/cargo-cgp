//! The facts that causes in a struct's field carry for their `help`s alone, which are not part of a
//! cause's identity.

use cargo_cgp_borrow_shape::BorrowShape;

use crate::ReadAs;

/// What a missing field's `help`s can name. It rides on a [`Field`](crate::Field) but is not part
/// of the leaf's identity, which [`CauseIdentity`](cargo_cgp_cause::CauseIdentity) gives without
/// it. So one missing field reached through requirements that state its type differently stays one
/// cause, and [`CanReconcileCause`](cargo_cgp_cause::CanReconcileCause) keeps only what every route
/// agrees on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct FieldFix {
    /// Whether adding the field is confirmed to fix the cause: its struct implements `HasField` for
    /// another field, so it derives it. A struct with no `HasField` impl may lack the derive too.
    pub confirmed: bool,
    /// The type the requirement gives the field (the `f64` of
    /// `HasField<Symbol!("height"), Value = f64>`), or `None` when no requirement states a concrete
    /// one.
    pub ty: Option<FieldTyText>,
    /// A field the struct carries whose name is a likely slip of the missing one (`similar_name` in
    /// `cargo-cgp-similar`), such as `first_name` for `frist_name`.
    pub similar: Option<String>,
    /// The `Index<N>` tag of the tuple field the missing field's name is the position of, when the
    /// struct is a tuple struct and the tag was written as `Symbol!("N")`.
    pub index_tag: Option<String>,
}

/// The type that a requirement gives a field, as its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FieldTyText {
    /// A struct can declare the field with the text as it is.
    Writable(String),
    /// The text leaves out a lifetime that a struct has to name, as `&str` does.
    OmitsLifetime(String),
}

/// What a `help` names for a [`CopiedFieldNotCopy`](crate::CopiedFieldNotCopy): the borrowed form
/// of the field's type, whether `CloneField` serves it, and what the field is read from. It also
/// holds the type that the field is read as, which tells whether another cause explains this one.
/// None of it is part of the leaf's identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct CopiedFieldFix {
    /// The borrowed form of the field's type.
    pub borrow: BorrowShape,
    /// Whether the solver confirms that the field's type is `Clone`, so `CloneField` reads it.
    pub clone: bool,
    /// What the argument reads the field from, or `None` when it is not known, or not the same for
    /// every route to the cause.
    pub source: Option<ReadSource>,
    /// The abstract type that the field is read as, or `None` when it is read as any other type, or
    /// not as the same one on every route to the cause.
    pub read_as: Option<ReadAs>,
}

/// What an `#[implicit]` argument reads its field from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadSource {
    /// The context, as a bare `#[implicit]` does.
    Context,
    /// Another argument, as `#[implicit(in request)]` does.
    Argument,
}
