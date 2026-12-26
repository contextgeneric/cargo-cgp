//! Conflicts of an entry that shares its place with entries of other tables or for other keys.
//!
//! A macro of the program writes its entries at one place, so the caret does not tell which of them
//! collides. The tool takes the one that overlaps the entry at rustc's other label. It therefore
//! tells apart two instances of a generic context, two contexts of one name, the paths that two
//! contexts redirect a key to, and two keys of one table.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010 CGP-E014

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

#[cgp_impl(new GreetBye)]
impl Greeter {
    fn greet(&self) -> String {
        "bye".to_owned()
    }
}

macro_rules! wire {
    ($($context:tt)*) => {
        delegate_components! {
            $($context)* {
                GreeterComponent: GreetHello,
            }
        }
    };
}

pub struct App<T>(pub T);

pub struct Shop;

wire!(Shop);
wire!(App<u8>);

delegate_components! {
    App<u16> {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the block above wires `App<u16>` already.
wire!(App<u16>);

pub mod upstairs {
    pub struct Desk;
}

pub mod downstairs {
    pub struct Desk;
}

wire!(upstairs::Desk);

delegate_components! {
    downstairs::Desk {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the block above wires the `Desk` of `downstairs` already.
wire!(downstairs::Desk);

pub struct Generic<T>(pub T);

delegate_components! {
    <T> Generic<T> {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the block above wires every `Generic<T>`.
wire!(Generic<bool>);

macro_rules! redirect {
    ($context:ident, $path:ident) => {
        delegate_components! {
            $context {
                GreeterComponent => @app.$path,
            }
        }
    };
}

pub struct Mall;

pub struct Park;

redirect!(Park, first);
redirect!(Mall, second);

// MISTAKE: the macro redirects the component of `Mall` to `@app.second` already.
delegate_components! {
    Mall {
        GreeterComponent => @app.third,
    }
}

macro_rules! wire_paths {
    ($context:ident, $($key:ident)*) => {
        delegate_components! {
            $context {
                $( @app.$key: GreetHello, )*
            }
        }
    };
}

pub struct Tower;

wire_paths!(Tower, one two);

// MISTAKE: the macro wires `@app.two` already.
delegate_components! {
    Tower {
        @app.two: GreetBye,
    }
}

fn main() {}
