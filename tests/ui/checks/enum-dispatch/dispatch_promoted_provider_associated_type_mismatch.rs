//! A payload that is wired to a provider of another component behind an adapter.
//!
//! The dispatch of `Money` takes `Output` from `Coin`, whose provider gives `u8`. The payload
//! `Note` is wired to `Promote<PrintLabel>`, which computes by a `Producer` that gives a
//! `String`. No bound of the adapter is on `Computer`, so the output has to name the adapter,
//! and not `UseContext`, which the program does not write.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E116

use cgp::core::component::UseDispatch;
use cgp::extra::handler::{Computer, ComputerComponent, Producer, ProducerComponent, Promote};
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

#[cgp_impl(new PrintLabel)]
impl<Code> Producer<Code> {
    type Output = String;

    fn produce(&self, _code: PhantomData<Code>) -> String {
        "note".to_owned()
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
        @ComputerComponent.<Code> Code.Note: Promote<PrintLabel>,
        @ComputerComponent.<Code> Code.Money: UseDispatch,
    }
}

check_components! {
    App {
        ComputerComponent: ((), Money),
    }
}

fn main() {}
