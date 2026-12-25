//! The questions of how a type reads in a message.

use cgp::prelude::*;

use crate::HasTyType;

/// Writing a type for a message.
#[cgp_component(TyRenderer)]
#[use_type(HasTyType.Ty)]
pub trait CanRenderTy {
    /// The type `ty` as a message names it. It prints as in the compiler's own messages, by its
    /// shortest path, except for these:
    ///
    /// - A list of types reads as the macro that writes it: `Product![…]` or `Sum![…]`, or
    ///   `Struct!` or `Enum!` where each element is a field or a variant. The elements read this
    ///   way too, and so do the elements of a tuple.
    /// - A type that a call leaves open reads as `_`.
    ///
    /// A list with elements inside another type, such as the argument of a `Vec`, keeps the
    /// compiler's form, which the text passes over the whole message rewrite. An empty list reads
    /// as `Product![]` or `Sum![]` at any depth.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn render_ty(&self, ty: Ty) -> String;
}

/// Printing a type as the compiler does.
#[cgp_component(TyPrinter)]
#[use_type(HasTyType.Ty)]
pub trait CanPrintTy {
    /// The type `ty` as the compiler's own messages print it, by its shortest path and with its
    /// lifetimes erased, such as `UseType<String>` for the provider of an entry. A list of types
    /// keeps the compiler's form, which [`CanRenderTy`] writes as its macro.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn print_ty(&self, ty: Ty) -> String;
}

/// Printing a type before the compiler has worked out its shortest paths.
#[cgp_component(OwnNameTyPrinter)]
#[use_type(HasTyType.Ty)]
pub trait CanPrintTyByOwnName {
    /// The type `ty` as the compiler prints it, but with each type in it by its own name, without a
    /// path, so two types of one name read alike. The own name of a type of another crate is the
    /// one on the shortest public path to it, which a re-export can change.
    ///
    /// A reference prints without its lifetime. Any other lifetime stays, as in `Life<'static>`,
    /// which [`CanPrintTy`] erases.
    ///
    /// The answer needs none of the compiler's shortest paths, so a decision on an error of any
    /// phase can ask it.
    fn print_ty_by_own_name(&self, ty: Ty) -> String;
}

/// Printing a type with its lifetimes.
#[cgp_component(LifetimeTyPrinter)]
#[use_type(HasTyType.Ty)]
pub trait CanPrintTyWithLifetimes {
    /// The type `ty` as the compiler's own messages print it, by its shortest path and with each
    /// lifetime by its name, such as `&'static str` or `Borrowed<'a>`. A list of types keeps the
    /// compiler's form.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn print_ty_with_lifetimes(&self, ty: Ty) -> String;
}
