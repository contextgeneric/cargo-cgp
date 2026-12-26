//! A foreign type registered into a foreign namespace that has an entry for a type alone.
//!
//! The tool knows a namespace by an entry for a component or a path, which `TextNamespace` lacks.
//! It takes the impl for one of an ordinary trait, and rustc's error stays.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none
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
