//! A lookup that grows in two branches of one provider, which also reads a field that the context
//! lacks.
//!
//! `ShowNested` requires both `CanShow<Vec<T>>` and `CanShow<Option<T>>`, and reads `volume`, which
//! `App` does not declare. rustc's error is about the field, and so is the tool's, by the way from
//! the first type alone. That the lookup grows shows once the field is there.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>, CanShow<Option<T>>)]
impl<T> Shower<T> {
    fn show(&self, _value: T, #[implicit] volume: u8) {
        println!("at {volume}");
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        ShowerComponent: ShowNested,
    }
}

check_components! {
    App {
        ShowerComponent: u8,
    }
}

fn main() {}
