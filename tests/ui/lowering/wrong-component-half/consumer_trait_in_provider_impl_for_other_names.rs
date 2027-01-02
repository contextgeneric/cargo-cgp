//! `#[cgp_impl]` headers that name the consumer trait, for arguments that differ in a name, an
//! index, or behind an alias.
//!
//! `Symbol!("name")` and `Symbol!("nama")` are one type over other constants, and so are `Index<0>`
//! and `Index<1>`. `Number` stands for `u32`. The checks for `Symbol!("nama")`, `Index<1>`, and
//! `u16` fail with the right header too, so each keeps a report beside those on the headers.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E032 CGP-E101 CGP-E102 CGP-E115

use cgp::core::field::types::Index;
use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self);
}

pub type Number = u32;

#[cgp_impl(new ShowName)]
impl CanShow<Symbol!("name")> {
    fn show(&self) {}
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowName,
    }
}

check_components! {
    App {
        ShowerComponent: [
            Symbol!("name"),
            Symbol!("nama"),
        ],
    }
}

#[cgp_impl(new ShowFirst)]
impl CanShow<Index<0>> {
    fn show(&self) {}
}

pub struct Shop;

delegate_components! {
    Shop {
        ShowerComponent: ShowFirst,
    }
}

check_components! {
    Shop {
        ShowerComponent: [Index<0>, Index<1>],
    }
}

#[cgp_impl(new ShowNumber)]
impl CanShow<Number> {
    fn show(&self) {}
}

pub struct Robot;

delegate_components! {
    Robot {
        ShowerComponent: ShowNumber,
    }
}

check_components! {
    Robot {
        ShowerComponent: [u32, u16],
    }
}

fn main() {}
