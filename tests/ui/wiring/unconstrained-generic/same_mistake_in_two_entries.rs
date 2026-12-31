//! The same mistake in the entries of two contexts that have one name.
//!
//! `first::App` and `second::App` each have an entry whose key skips its parameter (`[CGP-E019]`),
//! and a `for` loop whose key skips its variable (`[CGP-E017]`). The errors of the two contexts
//! read alike, and each entry gets its own. The compiler reports a parameter once for each impl of
//! its entry, and the two variables of a loop apart, which leaves one report for each entry.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E017 CGP-E019

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetWith<T>)]
impl<T> Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowNothing)]
impl<T> Shower<T> {
    fn show(&self, _value: &T) -> String {
        String::new()
    }
}

cgp_namespace! {
    new Units {
        u8: ShowNothing,
    }
}

mod first {
    use super::*;

    pub struct App;

    // MISTAKE: neither key uses the parameter that its entry declares.
    delegate_components! {
        App {
            open ShowerComponent;

            for <T, Provider> in Units {
                @ShowerComponent.u8: Provider,
            }

            <T> GreeterComponent: GreetWith<T>,
        }
    }
}

mod second {
    use super::*;

    pub struct App;

    // MISTAKE: the same as in `first`.
    delegate_components! {
        App {
            open ShowerComponent;

            for <T, Provider> in Units {
                @ShowerComponent.u8: Provider,
            }

            <T> GreeterComponent: GreetWith<T>,
        }
    }
}

fn main() {}
