//! Orphan registrations that two calls of one macro of the program write.
//!
//! Both impls stand at one place. The tool takes the one that comes from the macro call that the
//! error is at, so each `[CGP-E022]` names its own key.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).

//@aux-build: cgp-test-crate-a
//@quality: acceptable
//@codes: CGP-E022

use cgp_test_crate_a::{AppNamespace, GreetHello};

macro_rules! register {
    ($key:ty) => {
        impl AppNamespace<()> for $key {
            type Delegate = GreetHello;
        }
    };
}

// MISTAKE: neither the keys nor the namespace are of this crate.
register!(u8);
register!(u16);

fn main() {}
