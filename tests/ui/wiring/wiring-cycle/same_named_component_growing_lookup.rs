//! A lookup that grows, in a component that shares its name with another one.
//!
//! `ShowNested` provides `text::Shower<T>` by requiring `text::CanShow<Vec<T>>` of the same
//! context. The headline, the larger requirement in it, and the `help` name the traits with their
//! module.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

pub mod text {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<T> {
        fn show(&self, value: T);
    }
}

pub mod html {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<T> {
        fn show(&self, value: T);
    }
}

#[cgp_impl(new ShowNested)]
#[uses(text::CanShow<Vec<T>>)]
impl<T> text::Shower<T> {
    fn show(&self, value: T) {
        text::CanShow::show(self, vec![value]);
    }
}

pub struct App;

delegate_components! {
    App {
        text::ShowerComponent: ShowNested,
    }
}

check_components! {
    App {
        text::ShowerComponent: u8,
    }
}

fn main() {}
