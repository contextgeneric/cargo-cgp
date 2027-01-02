//! Consumer traits in `#[cgp_impl]` headers that write them in other forms: by a path, with a
//! lifetime, with arguments, and through a macro of the program.
//!
//! Each header gets one `[CGP-E032]`, and the errors that follow from it are dropped, also where
//! the program's macro takes the trait's name as an argument, which then stands outside the impl.
//! The wrong key that `ShowByte` names in its attribute is a mistake of its own, so its error
//! stays.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E032

use cgp::prelude::*;

pub mod shop {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        type Out;

        fn greet(&self) -> Self::Out;
    }

    #[cgp_component(Reader)]
    pub trait CanRead<'a, T: 'a> {
        fn read(&self, from: &'a T);
    }

    #[cgp_component(Shower)]
    pub trait CanShow<T> {
        fn show(&self, value: &T);
    }

    #[cgp_component(Runner)]
    pub trait CanRun {
        fn run(&self);
    }
}

use shop::{CanRead, CanRun, CanShow};

#[cgp_impl(new GreetByte)]
impl shop::CanGreet {
    type Out = u8;

    fn greet(&self) -> Self::Out {
        1
    }
}

#[cgp_impl(new ReadNothing)]
impl<'a, T: 'a> CanRead<'a, T> {
    fn read(&self, _from: &'a T) {}
}

#[cgp_impl(new ShowList)]
impl<T> CanShow<Vec<T>> {
    fn show(&self, _value: &Vec<T>) {}
}

// MISTAKE: `shop` has no `CanShowKey`.
#[cgp_impl(new ShowByte: shop::CanShowKey)]
impl CanShow<u8> {
    fn show(&self, _value: &u8) {}
}

macro_rules! run_with {
    ($provider:ident, $trait_name:path) => {
        #[cgp_impl(new $provider)]
        impl $trait_name {
            fn run(&self) {}
        }
    };
}

run_with!(RunByArgument, CanRun);

fn main() {}
