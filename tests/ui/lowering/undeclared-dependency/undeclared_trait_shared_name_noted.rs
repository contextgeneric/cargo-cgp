//! Calls of `describe` where the `#[cgp_fn]` trait `Describe` and the consumer trait `CanDescribe`
//! both declare it.
//!
//! In `by_method`, a note of rustc's error points at `Describe`, so the tool names that trait. A
//! consumer trait comes first otherwise, as in `by_path`, where the tool names `CanDescribe`
//! although only `Describe` is in scope. A trait that the function declares is passed over, so
//! `declared_first` gets a `[CGP-E030]` for `Describe`. Its receiver is a clone of `Value`, which
//! `#[uses]` cannot bound.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030

pub mod counted {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn describe(&self, #[implicit] count: &u64) -> String {
        count.to_string()
    }
}

pub mod component {
    use cgp::prelude::*;

    #[cgp_component(Describer)]
    pub trait CanDescribe {
        fn describe(&self) -> String;
    }
}

pub mod by_method {
    use cgp::prelude::*;

    use super::counted::Describe;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        self.describe()
    }
}

pub mod by_path {
    use cgp::prelude::*;

    use super::counted::Describe;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        Self::describe(self)
    }
}

pub mod declared_first {
    use cgp::prelude::*;

    use super::component::CanDescribe;

    #[cgp_fn]
    #[uses(CanDescribe)]
    pub fn greet<Value: Clone>(&self, value: &Value) -> String {
        value.clone().describe()
    }
}

fn main() {}
