//! A provider-trait impl without `#[cgp_provider]`, beside a check entry that names no parameters.
//!
//! `ShowUnit` provides the component at `()`, and its impl lacks the macro, which is `[CGP-E039]`.
//! The entry `ShowerComponent` names no parameters, so it checks the component at `()` and fails on
//! `ShowUnit`. The tool drops a check that only restates `[CGP-E039]`. This entry has a mistake of
//! its own, so the tool reports it as `[CGP-E060]`.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).

//@quality: acceptable
//@codes: CGP-E039 CGP-E060

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowNumber)]
impl Shower<u32> {
    fn show(&self, value: &u32) -> String {
        value.to_string()
    }
}

pub struct ShowUnit;

impl<Context> Shower<Context, ()> for ShowUnit {
    fn show(_context: &Context, _value: &()) -> String {
        "()".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        open ShowerComponent;

        @ShowerComponent.u32: ShowNumber,
        @ShowerComponent.(): ShowUnit,
    }
}

check_components! {
    App {
        ShowerComponent,
    }
}

fn main() {}
