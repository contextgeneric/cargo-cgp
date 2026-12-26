//! Two CGP traits that declare the method `describe`: the consumer trait `CanDescribe`, and the
//! `#[cgp_fn]` trait `Describe`, which the module imports.
//!
//! The notes of rustc's error point at neither. The tool names `Describe`, since that trait alone
//! is in scope.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

use cgp::prelude::*;

pub mod named {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn describe(&self, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

pub mod component {
    use cgp::prelude::*;

    #[cgp_component(Describer)]
    pub trait CanDescribe {
        fn describe(&self) -> String;
    }
}

use named::Describe;

#[cgp_fn]
pub fn greet(&self) -> String {
    self.describe()
}

fn main() {}
