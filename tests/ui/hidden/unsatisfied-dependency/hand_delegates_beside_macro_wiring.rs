//! Hand-written `DelegateComponent` impls beside entries that `delegate_components!` writes.
//!
//! `App` wires `GreeterComponent` by hand and `FarewellComponent` by the macro, and `Other` wires
//! `GreeterComponent` by the macro. Neither macro entry gives `App` an `IsProviderFor` impl for
//! `GreeterComponent`, so its call is `[CGP-E128]`. The call on `Service<u16>` fails for the same
//! reason and keeps rustc's `E0599`. The tool takes the impl that the macro wrote for `Service<u8>`
//! as one of `Service<u16>`, since it compares the struct without its arguments.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E128

use std::marker::PhantomData;

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Farewell)]
pub trait CanFarewell {
    fn farewell(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

#[cgp_impl(new SayBye)]
impl Farewell {
    fn farewell(&self) -> String {
        "bye".to_owned()
    }
}

pub struct Other;

delegate_components! {
    Other {
        GreeterComponent: GreetHello,
    }
}

pub struct App;

delegate_components! {
    App {
        FarewellComponent: SayBye,
    }
}

impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetHello;
}

pub struct Service<T>(pub PhantomData<T>);

delegate_components! {
    Service<u8> {
        GreeterComponent: GreetHello,
    }
}

impl DelegateComponent<GreeterComponent> for Service<u16> {
    type Delegate = GreetHello;
}

fn main() {
    App.greet();
    Service::<u16>(PhantomData).greet();
}
