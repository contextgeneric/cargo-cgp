//! A foreign type registered into a foreign namespace that has an entry for a type alone.
//!
//! The tool knows `TextNamespace` as a namespace by the macro that wrote it, also from another
//! crate, so the registration gets its `[CGP-E022]`.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).

//@quality: acceptable
//@codes: CGP-E022
//@aux-build: cgp-test-crate-a

use cgp::prelude::*;
use cgp_test_crate_a::{GreetHello, TextNamespace};

// MISTAKE: neither `u8` nor the namespace is of this crate.
cgp_namespace! {
    TextNamespace {
        u8: GreetHello,
    }
}

fn main() {}
