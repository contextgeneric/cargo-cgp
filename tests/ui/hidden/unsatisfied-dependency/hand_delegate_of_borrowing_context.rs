//! A hand-written `DelegateComponent` impl on a context with a lifetime, without the forwarding
//! `IsProviderFor`.
//!
//! The `[CGP-E128]` names the cause. Its help writes the context as `View<'_>`, which the macro
//! takes, so the entry compiles as it stands and makes the call work.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E128

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct View<'a>(pub &'a str);

impl<'a> DelegateComponent<GreeterComponent> for View<'a> {
    type Delegate = GreetHello;
}

pub fn need_every_view<T>(_value: T)
where
    for<'a> View<'a>: CanGreet,
{
}

pub fn run() {
    need_every_view(1_u8);
}

fn main() {}
