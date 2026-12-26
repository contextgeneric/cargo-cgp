//! Conflicts between entries that a program's own macro writes, whose carets share one source
//! range.
//!
//! `wire_greeter!` wires `App` twice, so rustc puts both of its labels on the macro's one entry.
//! The tool takes the two entries there that overlap. `wire_twice!` wires `Shop` and then `Mall`,
//! which a block of its own wires too. The entry of `Shop` stands at the caret as well, but only
//! that of `Mall` overlaps the one in the block, so the `[CGP-E010]` names `Mall`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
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
