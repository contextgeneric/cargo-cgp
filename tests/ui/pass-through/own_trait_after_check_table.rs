//! The program's own trait, written after a table whose check trait has the same name.
//!
//! `check_components!` derives `__CheckApp` for `App`, and the program declares a trait of that
//! name below the table. The later definition, where rustc puts its caret, is no check table's, so
//! the `E0428` must stay exactly as rustc prints it.
//! [own_trait_named_like_check_trait.rs](own_trait_named_like_check_trait.rs) has the trait first.
//!
//! CGP error class: none; plain Rust the tool passes through.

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

check_components! {
    App {
        GreeterComponent,
    }
}

// MISTAKE: the table above derives this name for `App`.
pub trait __CheckApp {}

fn main() {}
