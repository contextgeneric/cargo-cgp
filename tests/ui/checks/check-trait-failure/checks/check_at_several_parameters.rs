//! A check entry that names no parameters, for a component that one provider implements at several.
//!
//! `ShowSome` serves `String` and `u8`, and `bool` only on a context that can greet, which `App`
//! cannot. So the `[CGP-E060]` offers the first two, as a list.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E060

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

pub struct ShowSome;

#[cgp_provider]
impl<Context> Shower<Context, String> for ShowSome {
    fn show(_context: &Context, value: &String) -> String {
        value.clone()
    }
}

#[cgp_provider]
impl<Context> Shower<Context, u8> for ShowSome {
    fn show(_context: &Context, value: &u8) -> String {
        value.to_string()
    }
}

#[cgp_provider]
impl<Context> Shower<Context, bool> for ShowSome
where
    Context: CanGreet,
{
    fn show(context: &Context, _value: &bool) -> String {
        context.greet()
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowSome,
    }
}

// MISTAKE: the entry names no parameters.
check_components! {
    App {
        ShowerComponent,
    }
}

fn main() {}
