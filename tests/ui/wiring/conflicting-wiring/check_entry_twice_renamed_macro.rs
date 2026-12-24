//! An entry listed twice in a table whose check macro is imported under another name.
//!
//! The `E0119` of the renamed `check_components!` is the same `[CGP-E015]` as
//! `check_duplicate_entry` gets. The renamed `delegate_and_check_components!` repeats the
//! mistake: the wiring's `[CGP-E010]` states it, and a `[CGP-E015]` that names
//! `check_components!` follows. Under its own name, that macro gets the `[CGP-E010]` alone, as in
//! `delegate_and_check_entry_twice`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E010 CGP-E015

use cgp::prelude::{
    check_components as confirm, delegate_and_check_components as wire_and_confirm, *,
};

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

// MISTAKE: the table lists `GreeterComponent` twice.
confirm! {
    App {
        GreeterComponent,
        GreeterComponent,
    }
}

pub struct Shop;

// MISTAKE: the table lists `GreeterComponent` twice.
wire_and_confirm! {
    Shop {
        GreeterComponent: GreetHello,
        GreeterComponent: GreetHello,
    }
}

fn main() {}
