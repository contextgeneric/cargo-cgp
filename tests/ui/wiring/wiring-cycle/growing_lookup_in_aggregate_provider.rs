//! A lookup that grows, on a context that forwards its components to an aggregate provider.
//!
//! `Bundle` wires `ShowNested`, which provides `CanShow<T>` by requiring `CanShow<Vec<T>>`. The
//! tool names the first larger requirement. Its help names no provider, since the entry of `App`
//! names `Bundle`, and not the one whose requirement grows.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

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

delegate_components! {
    new Bundle {
        ShowerComponent: ShowNested,
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: Bundle,
    }
}

check_components! {
    App {
        ShowerComponent: u8,
    }
}

fn main() {}
