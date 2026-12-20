//! Two traits in scope with a method of one name and different outputs, one of whose results
//! reaches a CGP call.
//!
//! `MakeApp::make` returns `App` and `MakeGuest::make` returns `Guest`, and both traits are in
//! scope. `AppFactory.make().next_port()` calls `next_port`, whose `#[implicit] port: u16` needs a
//! `port` field. `App` lacks that field. The call-site anchor does not type a method call's result,
//! so the receiver stays untyped. rustc's `E0599` stays, and its note names the unmet
//! `App: HasField<Symbol!("port")>` among the bounds. A typer that guessed `make`'s output by its
//! name alone could take `Guest`. `Guest` has the field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
pub fn next_port(&self, #[implicit] port: u16) -> u16 {
    port + 1
}

#[derive(HasField)]
pub struct App {
    pub title: String,
}

#[derive(HasField)]
pub struct Guest {
    pub port: u16,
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
        Guest { port: 8080 }
    }
}

fn main() {
    let _ = AppFactory.make().next_port();
    let _ = GuestFactory.make().next_port();
}
