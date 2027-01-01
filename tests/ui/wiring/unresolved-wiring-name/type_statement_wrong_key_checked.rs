//! A wrong key in a `type` statement of `delegate_and_check_components!`, which checks it as well.
//!
//! The check of `OtherType`, of `OtherComponent`, and of `WithParams` fails on the key that the
//! statement names wrongly, so it says nothing new. `Apart` has a table of its own for the check,
//! whose error stays. `cgp_namespace!` takes the same statement, and checks nothing.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E063 CGP-E101 CGP-E102 CGP-E115

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct Label;

pub struct OtherType;

delegate_and_check_components! {
    OtherType {
        type Label = String;
    }
}

pub struct OtherComponent;

delegate_and_check_components! {
    OtherComponent {
        type GreeterComponent = String;
    }
}

pub struct WithParams;

delegate_and_check_components! {
    WithParams {
        #[check_params(u8, u16)]
        type Label = String;
    }
}

pub struct Apart;

delegate_components! {
    Apart {
        type GreeterComponent = String;
    }
}

check_components! {
    Apart {
        GreeterComponent,
    }
}

cgp_namespace! {
    new Names {
        type Label = String;
    }
}

fn main() {}
