//! A lookup that grows, on a context that wires its components by the paths of a namespace.
//!
//! `StartShow` provides `CanStart` by requiring `CanShow<u8>`, and `ShowNested` provides
//! `CanShow<T>` by requiring `CanShow<Vec<T>>`. The tool follows each redirect to its entry, names
//! the first larger requirement, and its help says to replace `ShowNested`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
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
