//! The questions of whether a requirement holds a type that nothing settles.

use cargo_cgp_facts::HasObligationType;
use cgp::prelude::*;

/// Telling a requirement on a type that a call leaves open.
#[cgp_component(OpenTypeRecognizer)]
#[use_type(HasObligationType.Obligation)]
pub trait CanRecognizeOpenType {
    /// Whether `obligation` holds, at any depth, a type that a call leaves open, or one that the
    /// bounds of an impl leave open in turn. Such a requirement fails for want of the type, so it
    /// says nothing about the program.
    fn holds_open_type(&self, obligation: Obligation) -> bool;
}

/// Telling a requirement on a type that another error spoiled.
#[cgp_component(TypeErrorRecognizer)]
#[use_type(HasObligationType.Obligation)]
pub trait CanRecognizeTypeError {
    /// Whether `obligation` holds, at any depth, a type that an earlier error kept the compiler
    /// from working out. Such a type fits every impl, so what follows from it is no cause.
    fn holds_type_error(&self, obligation: Obligation) -> bool;
}
