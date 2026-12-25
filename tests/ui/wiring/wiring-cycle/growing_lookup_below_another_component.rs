//! A check of a component whose provider requires a lookup of another component that grows at every
//! step.
//!
//! `StartShow` provides `CanStart` by requiring `CanShow<u32>`, and `ShowNested` provides
//! `CanShow<T>` by requiring `CanShow<Vec<T>>`. The tool words the overflow as a lookup that grows,
//! but names the provider `StartShow` as the larger type. It takes the first obligation that a
//! later one repeats with other types, which is here the provider trait `Starter` of the context
//! and then of `StartShow`. The help therefore names no provider, where `ShowNested` is the one to
//! replace.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Starter)]
pub trait CanStart {
    fn start(&self);
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>)]
impl<T> Shower<T> {
    fn show(&self, value: T) {
        self.show(vec![value]);
    }
}

#[cgp_impl(new StartShow)]
#[uses(CanShow<u32>)]
impl Starter {
    fn start(&self) {
        self.show(1);
    }
}

pub struct App;

delegate_components! {
    App {
        StarterComponent: StartShow,
        ShowerComponent: ShowNested,
    }
}

check_components! {
    App {
        StarterComponent,
    }
}

fn main() {}
