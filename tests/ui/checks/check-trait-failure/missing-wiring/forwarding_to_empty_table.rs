//! An aggregate provider that forwards a component to a table without any entry.
//!
//! `Bundle` forwards `GreeterComponent` to `Spare`, and nothing on `Spare` shows that it is a
//! table. The lookup does, since the entry of `Bundle` asks for it. The cause is the entry that
//! `Spare` lacks, and not that `Spare` is no provider. The caret is on the forwarding entry, with a
//! label on the check.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E114

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

/// A table without an entry.
pub struct Spare;

delegate_components! {
    new Bundle {
        GreeterComponent -> Spare,
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: Bundle,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
