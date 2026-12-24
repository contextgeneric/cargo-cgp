//! Conflicts between entries that a program's own macro writes, whose carets share one source
//! range.
//!
//! `wire_greeter!` wires `App` twice, so rustc puts both carets on the macro's one entry, and the
//! tool finds no second place to compare. It keeps both of rustc's `E0119`s. `wire_twice!` wires
//! `Shop` and then `Mall`, which a block of its own wires too. The tool takes the first entry at
//! the caret, which is `Shop`'s, so its `[CGP-E010]` names `Shop` where `Mall` has the conflict.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E010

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

macro_rules! wire_greeter {
    ($context:ident) => {
        delegate_components! {
            $context {
                GreeterComponent: GreetHello,
            }
        }
    };
}

pub struct App;

wire_greeter!(App);

// MISTAKE: the macro wires `App` already.
wire_greeter!(App);

macro_rules! wire_twice {
    ($context:ident) => {
        delegate_components! {
            $context {
                GreeterComponent: GreetHello,
            }
        }
    };
}

pub struct Shop;

pub struct Mall;

wire_twice!(Shop);

delegate_components! {
    Mall {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the block above wires `Mall` already.
wire_twice!(Mall);

fn main() {}
