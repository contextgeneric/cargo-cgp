//! Impls of a table's own check trait that the program writes, in other shapes than a copy.
//!
//! The impl for `App` covers every parameter, so it only overlaps the entry. The one for `Shop`
//! names its type parameter otherwise than the table does. The table of `Mall` also lists its entry
//! twice. Each `[CGP-E015]` says that the table checks the entry twice, and its `help` asks to
//! remove one of two entries. Only the table of `Mall` has two, and the label there is on the impl.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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

delegate_components! {
    App {
        ShowerComponent: ShowNothing,
    }
}

check_components! {
    #[check_trait(CheckApp)]
    App {
        ShowerComponent: u8,
    }
}

// MISTAKE: the table above writes the impl for `u8`.
impl<T> CheckApp<ShowerComponent, T> for App {}

pub struct Shop<T>(pub T);

delegate_components! {
    <T> Shop<T> {
        GreeterComponent: GreetHello,
    }
}

check_components! {
    #[check_trait(CheckShop)]
    <T> Shop<T> {
        GreeterComponent,
    }
}

// MISTAKE: the table above writes this impl.
impl<Item> CheckShop<GreeterComponent, ()> for Shop<Item> {}

pub struct Mall;

delegate_components! {
    Mall {
        GreeterComponent: GreetHello,
    }
}

// MISTAKE: the table lists the entry twice.
check_components! {
    #[check_trait(CheckMall)]
    Mall {
        GreeterComponent,
        GreeterComponent,
    }
}

// MISTAKE: the table above writes this impl.
impl CheckMall<GreeterComponent, ()> for Mall {}

fn main() {}
