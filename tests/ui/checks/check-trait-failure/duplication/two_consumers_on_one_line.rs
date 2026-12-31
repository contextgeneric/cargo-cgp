//! Two components that fail on one bound, checked on one line.
//!
//! Both providers need `String: Shown`, so rustc reports the bound once for each entry of the
//! check, with the same headline. The tool keeps that headline, since it names the cause, and only
//! the chain below it says which consumer trait is affected. Both chains must show, as they do when
//! the entries stand on two lines.
//!
//! CGP error class: [check-trait failure](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md)

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

pub trait Shown {}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetBy<T>)]
impl<T: 'static> Greeter
where
    T: Shown,
{
    fn greet(&self) {}
}

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_impl(new WaveBy<T>)]
impl<T: 'static> Waver
where
    T: Shown,
{
    fn wave(&self) {}
}

pub struct Plain;

delegate_components! {
    Plain {
        GreeterComponent: GreetBy<String>,
        WaverComponent: WaveBy<String>,
    }
}

check_components! {
    Plain { GreeterComponent, WaverComponent }
}

fn main() {}
