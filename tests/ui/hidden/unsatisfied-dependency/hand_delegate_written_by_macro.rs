//! A `DelegateComponent` impl that the program's own macro writes, without `IsProviderFor`.
//!
//! `wire!` writes the entry of `GreeterComponent` on `App`, but not the `IsProviderFor` impl that
//! `delegate_components!` adds. So `greet` cannot be called. The tool reports the missing impl. It
//! gives no help to replace the entry, since the macro would write it again.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E128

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

macro_rules! wire {
    ($context:ty, $key:ty, $provider:ty) => {
        impl DelegateComponent<$key> for $context {
            type Delegate = $provider;
        }
    };
}

pub struct App;

wire!(App, GreeterComponent, GreetHello);

fn main() {
    App.greet();
}
