//! A lookup that grows in the type that the consumer trait is on, in two branches.
//!
//! `ShowWrapped` provides `CanShow` for a type by requiring it of both a `Vec` and an `Option` of
//! that type, so the requirements double at every step. The tool stops after a few steps, and names
//! `Vec<u32>` as the first larger type.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow {
    fn show(&self) -> String;
}

#[cgp_impl(new ShowWrapped)]
impl Shower
where
    Vec<Self>: CanShow,
    Option<Self>: CanShow,
    Self: Sized,
{
    fn show(&self) -> String {
        String::new()
    }
}

delegate_components! {
    u32 {
        ShowerComponent: ShowWrapped,
    }
}

delegate_components! {
    <T> Vec<T> {
        ShowerComponent: ShowWrapped,
    }
}

delegate_components! {
    <T> Option<T> {
        ShowerComponent: ShowWrapped,
    }
}

check_components! {
    u32 {
        ShowerComponent,
    }
}

fn main() {}
