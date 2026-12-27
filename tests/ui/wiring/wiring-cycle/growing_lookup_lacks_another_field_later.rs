//! A lookup that grows, where the first type and the larger ones each lead to a field of their own
//! that the context lacks.
//!
//! `ShowNested` shows a `T` by showing a `Vec<T>`, and asks for the label of `T`. The label of `u8`
//! reads `volume`, and that of every `Vec` reads `pitch`. `App` declares neither field, and the
//! headline names both. The second one comes back unchanged for every larger type, so it is no
//! repeat of the first, though both are missing fields.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_component(Labeler)]
pub trait CanLabel<T> {
    fn label(&self);
}

#[cgp_impl(new LabelByte)]
impl Labeler<u8> {
    fn label(&self, #[implicit] volume: u8) {
        println!("at {volume}");
    }
}

#[cgp_impl(new LabelList)]
impl<T> Labeler<Vec<T>> {
    fn label(&self, #[implicit] pitch: u8) {
        println!("at {pitch}");
    }
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>, CanLabel<T>)]
impl<T> Shower<T> {
    fn show(&self, _value: T) {}
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        open LabelerComponent;

        ShowerComponent: ShowNested,
        @LabelerComponent.u8: LabelByte,
        @LabelerComponent.<T> Vec<T>: LabelList,
    }
}

check_components! {
    App {
        ShowerComponent: u8,
    }
}

fn main() {}
