//! A call of a consumer trait by its path, whose provider reads a field of another type.
//!
//! `ShowVolume` reads `volume` as a `u8`, which `App` declares as an `f32`. rustc reports the call
//! as a type mismatch, on the type `App` in the path. The tool starts from no such call, so rustc's
//! text stays. It names the getter `CopyField` and the two types, and not the field of `App` in a
//! sentence of its own.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_impl(new ShowVolume)]
impl<T> Shower<T> {
    fn show(&self, _value: T, #[implicit] volume: u8) {
        println!("at {volume}");
    }
}

#[derive(HasField)]
pub struct App {
    pub volume: f32,
}

delegate_components! {
    App {
        ShowerComponent: ShowVolume,
    }
}

fn main() {
    <App as CanShow<u8>>::show(&App { volume: 1.0 }, 1);
}
