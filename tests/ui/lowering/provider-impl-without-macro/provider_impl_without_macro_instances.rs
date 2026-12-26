//! Providers whose impls lack `#[cgp_provider]`, checked as other instances than their impls name.
//!
//! Each impl is `[CGP-E039]`. The checks fail for that alone, so the tool drops them: a provider
//! that rustc writes with its module, one with a lifetime, a type, and a constant, one that leaves
//! its default argument out, one inside another provider, and one for a component with parameters.
//! rustc's error on each impl says which `IsProviderFor` impl is missing, over the impl's
//! parameters, and each check fails on an instance of it.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).

//@quality: acceptable
//@codes: CGP-E039

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Shower)]
pub trait CanShow<Value, Style> {
    fn show(&self, value: Value, style: Style);
}

pub mod polite {
    use super::*;

    pub struct GreetHello;

    impl<Context> Greeter<Context> for GreetHello {
        fn greet(_context: &Context) {}
    }
}

pub mod casual {
    pub struct GreetHello;
}

pub struct GreetTimes<'a, T: ?Sized, const N: usize>(pub &'a T);

impl<'a, Context, T: ?Sized, const N: usize> Greeter<Context> for GreetTimes<'a, T, N> {
    fn greet(_context: &Context) {}
}

pub struct GreetVia<Inner = UseContext>(pub Inner);

impl<Context, Inner> Greeter<Context> for GreetVia<Inner> {
    fn greet(_context: &Context) {}
}

pub struct ShowAs<Value>(pub Value);

impl<Context, Value, Style> Shower<Context, &'static Value, Style> for ShowAs<Value> {
    fn show(_context: &Context, _value: &'static Value, _style: Style) {}
}

#[cgp_impl(new GreetTwice<Inner>)]
#[use_provider(Inner: Greeter)]
impl<Inner> Greeter {
    fn greet(&self) {
        Inner::greet(self);
        Inner::greet(self);
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: polite::GreetHello,
        ShowerComponent: ShowAs<Vec<u8>>,
    }
}

check_components! {
    App {
        GreeterComponent,
        ShowerComponent: (&'static Vec<u8>, (bool, char)),
    }

    #[check_trait(CheckOtherProviders)]
    #[check_providers(GreetTimes<'static, str, 3>, GreetVia, GreetTwice<GreetVia<App>>)]
    App {
        GreeterComponent,
    }
}

fn main() {}
