//! A provider that reads a field by a tag of the program's own, whose type is not the one that it
//! requires.
//!
//! `App` implements `HasField` by hand for the tag `Volume`, with a `u32`, and `GreetByVolume`
//! requires a `u64` there. The tag spells no name, so the output cannot name a field. It must name
//! the tag and both types, and not say that `App` lacks `HasField<Volume>`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::core::field::traits::HasField;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u64;
}

pub struct Volume;

#[cgp_impl(new GreetByVolume)]
impl Greeter
where
    Self: HasField<Volume, Value = u64>,
{
    fn greet(&self) -> u64 {
        *self.get_field(PhantomData::<Volume>)
    }
}

pub struct App {
    pub volume: u32,
}

impl HasField<Volume> for App {
    type Value = u32;

    fn get_field(&self, _tag: PhantomData<Volume>) -> &u32 {
        &self.volume
    }
}

delegate_components! {
    App {
        GreeterComponent: GreetByVolume,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
