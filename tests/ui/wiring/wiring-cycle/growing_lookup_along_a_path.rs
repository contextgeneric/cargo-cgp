//! A lookup that grows, on a context that wires its components by the paths of a namespace.
//!
//! `StartShow` provides `CanStart` by requiring `CanShow<u8>`, and `ShowNested` provides
//! `CanShow<T>` by requiring `CanShow<Vec<T>>`. The tool names the redirect to the entry of
//! `StarterComponent` as the larger type, and its help names no provider, where `ShowNested` is the
//! one whose requirement grows.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Starter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanStart {
    fn start(&self);
}

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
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
#[uses(CanShow<u8>)]
impl Starter {
    fn start(&self) {
        self.show(1);
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @app.StarterComponent: StartShow,
        @app.ShowerComponent: ShowNested,
    }
}

check_components! {
    App {
        StarterComponent,
    }
}

fn main() {}
