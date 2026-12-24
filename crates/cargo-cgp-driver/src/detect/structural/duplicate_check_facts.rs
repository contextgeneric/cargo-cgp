//! What the decision on an entry that a check table lists twice asks of the compiler.

use cargo_cgp_check_tables::HasCheckImplType;
use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// Reading the check that an impl stands for.
#[cgp_component(CheckImplReader)]
#[use_type(HasDefIdType.DefId, HasCheckImplType.CheckImpl)]
pub trait CanReadCheckImpl {
    /// The check that the trait impl `impl_did` stands for, or `None` when `CanUseComponent` is not
    /// among the supertraits that the declaration of its trait lists. A table with
    /// `#[check_providers]` gives such a trait, so its impls stand for no check of a context.
    ///
    /// A trait of the program's own can list `CanUseComponent` more than once. The check is then of
    /// the component that comes first.
    fn check_impl_of(&self, impl_did: DefId) -> Option<CheckImpl>;
}

/// Telling a check of a table from one that the program writes.
#[cgp_component(TableCheckRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeTableCheck {
    /// Whether `check_components!` or `delegate_and_check_components!` wrote the impl `impl_did`,
    /// also where a macro of the program calls it. The macro is known by its definition, so an
    /// import under another name changes nothing, and a program's own macro of the same name does
    /// not count.
    fn is_table_check(&self, impl_did: DefId) -> bool;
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
