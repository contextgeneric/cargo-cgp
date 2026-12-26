//! A lookup that grows, whose provider also reads a field that the context lacks.
//!
//! `ShowNested` provides `CanShow<T>` by requiring `CanShow<Vec<T>>`, and reads `volume` as a `u8`,
//! which `App` does not declare. rustc's error is about the field, and so is the tool's. The
//! provider reads the field again for every larger type, and the tool shows the way from the first
//! one alone. That the lookup grows shows once the field is right.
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
#[uses(CanShow<Vec<T>>)]
impl<T> Shower<T> {
    fn show(&self, value: T, #[implicit] volume: u8) {
        println!("at {volume}");
        self.show(vec![value]);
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
