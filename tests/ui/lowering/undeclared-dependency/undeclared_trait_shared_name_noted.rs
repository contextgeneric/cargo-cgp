//! Calls of `describe` where the `#[cgp_fn]` trait `Describe` and the consumer trait `CanDescribe`
//! both declare it.
//!
//! In `by_method`, a note of rustc's error points at `Describe`. In `by_path`, no note does, and
//! the tool names `Describe` as well, since the module has that trait alone in scope. The receiver
//! in `declared_first` is a clone of `Value`, which `#[uses]` cannot bound, so rustc's error stays.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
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
