//! The same mistake in two check tables on one line, beside an error that rustc repeats there.
//!
//! `NotAKey` is no component's key. rustc reports it for each parameter in each table, with one
//! headline, so all four of its errors on the line are one block. It has a caret in the first table
//! and marks the place in the second one. The third table is on a line of its own and gets its own
//! error.
//!
//! The other two entries of the line also share a headline, since both providers need
//! `String: Shown`. They check two components, so both of their errors must show.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E062 CGP-E101 CGP-E102 CGP-E117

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

pub struct NotAKey;

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetBy<String>,
        WaverComponent: WaveBy<String>,
    }
}

// MISTAKE: `NotAKey` is no component's key, and `String` is not `Shown`.
check_components! {
    App { NotAKey: [u8, u16], GreeterComponent } #[check_trait(Second)] App { NotAKey: [u8, u16], WaverComponent }

    #[check_trait(Third)]
    App { NotAKey: [u8, u16] }
}

fn main() {}
