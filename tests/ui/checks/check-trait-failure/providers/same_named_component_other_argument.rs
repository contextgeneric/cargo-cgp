//! A provider for another argument of a component that shares its name with a second one.
//!
//! `ShowNumber` provides `text::Shower<u8>`, and `App` checks `text::ShowerComponent` with a `u16`.
//! The cause names the provider trait `text::Shower`, as the step above it does.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E127

use cgp::prelude::*;

pub mod text {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<T> {
        fn show(&self, value: T) -> String;
    }
}

pub mod html {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<T> {
        fn show(&self, value: T) -> String;
    }
}

#[cgp_impl(new ShowNumber)]
impl text::Shower<u8> {
    fn show(&self, value: u8) -> String {
        value.to_string()
    }
}

pub struct App;

delegate_components! {
    App {
        text::ShowerComponent: ShowNumber,
    }
}

check_components! {
    App {
        text::ShowerComponent: u16,
    }
}

fn main() {}
