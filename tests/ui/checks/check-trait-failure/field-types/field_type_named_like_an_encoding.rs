//! Fields of another type than a provider requires, where the required types are structs of the
//! program whose names end in the names of CGP's encodings.
//!
//! `MyPathCons` ends in `PathCons`, the cell of a type-level path, and `MySymbol` in `Symbol`, a
//! type-level string. The tool writes the encodings back in their readable form over the text of a
//! message, and finds each name also at the end of a longer one. The messages therefore name
//! `My@u8` and `MySymbol!("")`, which are no types.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E112

use std::marker::PhantomData;

use cgp::core::field::types::Nil;
use cgp::prelude::*;

pub struct MyPathCons<A, B>(pub PhantomData<(A, B)>);

pub struct MySymbol<const N: usize, T>(pub PhantomData<T>);

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &MyPathCons<u8, Nil>) {
        let _ = name;
    }
}

#[cgp_component(Labeler)]
pub trait CanLabel {
    fn label(&self);
}

#[cgp_impl(new PrintLabel)]
impl Labeler {
    fn label(&self, #[implicit] label: &MySymbol<0, Nil>) {
        let _ = label;
    }
}

#[derive(HasField)]
pub struct App {
    pub name: u32,
    pub label: u32,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
        LabelerComponent: PrintLabel,
    }
}

check_components! {
    App {
        GreeterComponent,
        LabelerComponent,
    }
}

fn main() {}
