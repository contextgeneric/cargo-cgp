//! Another type under the short name of a key, in each form of a `type` statement.
//!
//! `use std::fmt::Error;` takes the place of `cgp::core::error::error_type_provider::Error`, so the
//! statements of `Plain`, `List`, and `ByPath` name a type that is no key. In the list, the key
//! `Label` beside it is right. `Slot<T>` of `Generic` has a parameter of the statement, and no
//! abstract type is called `Slot`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E063

use std::fmt::Error;

use cgp::prelude::*;

use crate::label_type_provider::Label;

#[cgp_type]
pub trait HasLabelType {
    type Label;
}

pub struct Slot<T>(pub T);

pub struct AppError;

pub struct Plain;

delegate_components! {
    Plain {
        type Error = AppError;
    }
}

pub struct List;

delegate_components! {
    List {
        type [Label, Error] = AppError;
    }
}

pub struct ByPath;

delegate_components! {
    ByPath {
        namespace DefaultNamespace;

        type @cgp.core.error.Error = AppError;
    }
}

pub struct Generic;

delegate_components! {
    Generic {
        type <T> Slot<T> = Vec<T>;
    }
}

fn main() {}
