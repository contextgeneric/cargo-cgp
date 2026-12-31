//! A payload that is wired to a pipeline, whose last stage gives another type.
//!
//! The dispatch of `Money` takes `Output` from `Coin`, whose provider gives `u8`. The payload
//! `Note` is wired to `PipeHandlers`, a table of `cgp` that folds its list into a
//! `ComposeHandlers`. The output has to name that composition, whose last stage gives the
//! `String`, and not the first stage, which gives a `usize`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E116

use cgp::core::component::UseDispatch;
use cgp::extra::handler::{Computer, ComputerComponent, PipeHandlers};
use cgp::prelude::*;

pub struct Coin;
pub struct Note;

#[cgp_impl(new CountCoin)]
impl<Code> Computer<Code, Coin> {
    type Output = u8;

    fn compute(&self, _code: PhantomData<Code>, _coin: Coin) -> u8 {
        1
    }
}

#[cgp_impl(new MeasureNote)]
impl<Code> Computer<Code, Note> {
    type Output = usize;

    fn compute(&self, _code: PhantomData<Code>, _note: Note) -> usize {
        1
    }
}

#[cgp_impl(new PrintLength)]
impl<Code> Computer<Code, usize> {
    type Output = String;

    fn compute(&self, _code: PhantomData<Code>, length: usize) -> String {
        length.to_string()
    }
}

#[derive(CgpData)]
pub enum Money {
    Coin(Coin),
    Note(Note),
}

pub struct App;

delegate_components! {
    App {
        open ComputerComponent;

        @ComputerComponent.<Code> Code.Coin: CountCoin,
        @ComputerComponent.<Code> Code.Note: PipeHandlers<Product![MeasureNote, PrintLength]>,
        @ComputerComponent.<Code> Code.Money: UseDispatch,
    }
}

check_components! {
    App {
        ComputerComponent: ((), Money),
    }
}

fn main() {}
