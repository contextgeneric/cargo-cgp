//! Checks of `delegate_and_check_components!` tables that conflict while each entry is wired once.
//!
//! An entry that such a table lists twice is wired twice as well, so the tool drops the conflict
//! between its checks. No entry here is wired twice, so nothing else would report these. The table
//! of `App` names `u8` twice for one entry, and the `help` names the attribute. The one of `Shop`
//! names `T` and `u8`, which overlap. The program writes the check impl of `Mall` too, and the
//! `help` asks to remove it.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}

#[cgp_impl(new ShowNothing)]
impl<T> Shower<T> {
    fn show(&self, _value: T) -> String {
        String::new()
    }
}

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

pub struct App;

// MISTAKE: `#[check_params(...)]` names `u8` twice.
delegate_and_check_components! {
    App {
        #[check_params(u8, u8)]
        ShowerComponent: ShowNothing,
    }
}

pub struct Shop<T>(pub T);

// MISTAKE: the check for `T` covers the one for `u8` on `Shop<u8>`.
delegate_and_check_components! {
    <T> Shop<T> {
        #[check_params(T, u8)]
        ShowerComponent: ShowNothing,
    }
}

pub struct Mall;

delegate_and_check_components! {
    #[check_trait(CheckMall)]
    Mall {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the table above writes this impl.
impl CheckMall<GreeterComponent, ()> for Mall {}

fn main() {}
