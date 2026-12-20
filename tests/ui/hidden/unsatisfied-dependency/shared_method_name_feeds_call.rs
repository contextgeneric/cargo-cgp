//! Two traits in scope with a method of one name and different outputs, one of whose results
//! reaches a CGP call.
//!
//! `MakeApp::make` returns `App` and `MakeGuest::make` returns `Guest`, and both traits are in
//! scope. `AppFactory.make().greet()` calls `greet`, whose `#[implicit] name: &str` needs a `name`
//! field that `App` lacks. rustc reports `E0599`, "no method named `greet` found for struct `App`",
//! and names no field. The tool keeps rustc's output, so the missing `name` is absent from it. A
//! typer that guessed `make`'s output by its name alone could take `Guest`, which has the field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
pub fn greet(&self, #[implicit] name: &str) -> String {
    format!("Hello, {name}!")
}

#[derive(HasField)]
pub struct App {
    pub title: String,
}

#[derive(HasField)]
pub struct Guest {
    pub name: String,
}

pub trait MakeApp {
    fn make(&self) -> App;
}

pub trait MakeGuest {
    fn make(&self) -> Guest;
}

pub struct AppFactory;

pub struct GuestFactory;

impl MakeApp for AppFactory {
    fn make(&self) -> App {
        App {
            title: "main".to_owned(),
        }
    }
}

impl MakeGuest for GuestFactory {
    fn make(&self) -> Guest {
        Guest {
            name: "Ada".to_owned(),
        }
    }
}

fn main() {
    let _ = AppFactory.make().greet();
    let _ = GuestFactory.make().greet();
}
