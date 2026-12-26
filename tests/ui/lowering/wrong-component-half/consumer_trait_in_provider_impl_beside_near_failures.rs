//! `#[cgp_impl]` headers that name the consumer trait, beside checks that fail with the right
//! header too.
//!
//! Each header is `[CGP-E032]`. The impl for `GreetWith<u8>` does not serve `GreetWith<u16>`, and
//! `casual::GreetPair` only shares its name with the provider of the module `polite`. Both checks
//! therefore keep a report of their own.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E032 CGP-E101 CGP-E102 CGP-E115

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreetWith<T>(pub T);

#[cgp_impl(GreetWith<u8>)]
impl CanGreet {
    fn greet(&self) {}
}

pub mod polite {
    use super::*;

    #[cgp_impl(new GreetPair<T>)]
    impl<T> CanGreet {
        fn greet(&self) {}
    }
}

pub mod casual {
    pub struct GreetPair<T>(pub T);
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetWith<u16>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

pub struct Robot;

delegate_components! {
    Robot {
        GreeterComponent: casual::GreetPair<u8>,
    }
}

check_components! {
    Robot {
        GreeterComponent,
    }
}

fn main() {}
