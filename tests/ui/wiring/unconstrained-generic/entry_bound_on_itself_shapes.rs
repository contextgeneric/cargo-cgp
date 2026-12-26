//! Entries by hand whose only use of a parameter is a bound on the entry itself, in other forms.
//!
//! `Kiosk` writes the bound on `Self` and has a lifetime, and the entry for `Left` is one of a
//! namespace. The tool counts each bound as binding `U`, so rustc's `E0207`s stay. In `Shop`, the
//! bound is on the entry of another key. It does bind `U`, and that entry is right.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

cgp_namespace! {
    new TableA {
        GreeterComponent: GreetHello,
    }
}

pub struct Left;

pub struct Kiosk<'a, T>(pub &'a T);

// MISTAKE: the bound asks the entry for its own provider.
impl<'a, T, U> DelegateComponent<GreeterComponent> for Kiosk<'a, T>
where
    Self: DelegateComponent<GreeterComponent, Delegate = U>,
{
    type Delegate = U;
}

// MISTAKE: the bound asks the entry for its own provider.
impl<Table, U> TableA<Table> for Left
where
    Left: TableA<Table, Delegate = U>,
{
    type Delegate = U;
}

pub struct Shop<T>(pub T);

impl<T> DelegateComponent<Left> for Shop<T> {
    type Delegate = GreetHello;
}

impl<T, U> DelegateComponent<GreeterComponent> for Shop<T>
where
    Shop<T>: DelegateComponent<Left, Delegate = U>,
{
    type Delegate = U;
}

fn main() {}
