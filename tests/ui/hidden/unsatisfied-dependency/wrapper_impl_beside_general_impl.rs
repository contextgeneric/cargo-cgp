//! A wrapper of a context whose own impl of an ordinary trait stands beside an impl for any type.
//!
//! `Server<App>` has two impls of `CanServe`. The one for the wrapper needs `App: CanShow`, whose
//! provider reads the field `name`, which `App` lacks. The other takes every `IsSmall` type. The
//! wrapper-chain anchor follows the wrapper's own impl, wherever it is defined.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow {
    fn show(&self) -> String;
}

#[cgp_impl(new ShowName)]
impl Shower {
    fn show(&self, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

pub trait IsSmall {}

pub trait CanServe {}

pub struct Server<Context>(pub Context);

impl<Context: CanShow> CanServe for Server<Context> {}

impl<Value: IsSmall> CanServe for Value {}

#[derive(HasField)]
pub struct App {
    pub port: u16,
}

delegate_components! {
    App {
        ShowerComponent: ShowName,
    }
}

pub trait CanStart: CanServe {}

impl CanStart for Server<App> {}

fn main() {}
