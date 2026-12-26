//! A check entry beside an impl that the program writes of the table's own check trait.
//!
//! `#[check_trait(CheckApp)]` gives the check trait a name that the program can use. The table
//! lists `GreeterComponent` once, and the program implements `CheckApp` for the same context by
//! hand. The caret is on the table's impl, whichever of the two comes first, and the label is on
//! the other one. The tool reads that impl at the label, so the `[CGP-E015]` says that the program
//! writes it, and its `help` asks to remove it.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the table below writes this impl.
impl CheckApp<GreeterComponent, ()> for App {}

check_components! {
    #[check_trait(CheckApp)]
    App {
        GreeterComponent,
    }
}

pub struct Shop;

delegate_components! {
    Shop {
        GreeterComponent: GreetHello,
    }
}

check_components! {
    #[check_trait(CheckShop)]
    Shop {
        GreeterComponent,
    }
}

// MISTAKE: the table above writes this impl.
impl CheckShop<GreeterComponent, ()> for Shop {}

fn main() {}
