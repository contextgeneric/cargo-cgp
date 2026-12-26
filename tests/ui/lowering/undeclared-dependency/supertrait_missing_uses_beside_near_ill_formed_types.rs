//! Providers that do not declare a requirement and write its type by the whole path, beside other
//! mistakes of the same kinds.
//!
//! `PickCasually` writes a type of another trait of the same name. `PickByName` has a method with a
//! bound of its own, and `PickNamed` a type that needs `HasName` of the context as well. None of
//! these three goes away with the declaration that the `[CGP-E036]` names, so rustc's errors on
//! them stay, on the generated `__Context__`. The errors on the type of the requirement alone are
//! dropped.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub mod polite {
    pub trait HasPart {
        type Part;
    }
}

pub mod casual {
    pub trait HasPart {
        type Part;
    }
}

pub trait HasName {
    fn name(&self) -> String;
}

pub struct Named<T: HasName>(pub T);

#[cgp_component(Picker)]
#[extend(polite::HasPart)]
pub trait CanPick {
    fn pick(&self) -> Option<<Self as polite::HasPart>::Part>;
}

#[cgp_impl(new PickCasually)]
impl Picker {
    fn pick(&self) -> Option<<Self as polite::HasPart>::Part> {
        let part: Option<<Self as casual::HasPart>::Part> = None;
        None
    }
}

#[cgp_impl(new PickByName)]
impl Picker {
    fn pick(&self) -> Option<<Self as polite::HasPart>::Part>
    where
        Self: HasName,
    {
        None
    }
}

#[cgp_impl(new PickNamed)]
impl Picker {
    fn pick(&self) -> Option<<Self as polite::HasPart>::Part> {
        let named: Option<(Named<Self>, <Self as polite::HasPart>::Part)> = None;
        None
    }
}

fn main() {}
