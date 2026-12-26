//! Foreign types with a parameter registered into foreign namespaces, by a macro and by hand.
//!
//! A key with a type, a constant, or a lifetime as its parameter has no wording, so each error
//! keeps rustc's text. The impl for `Local<T>` is legal.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none
//@aux-build: cgp-test-crate-a

use cgp::prelude::*;
use cgp_test_crate_a::{AppNamespace, GreetHello, TextNamespace};

pub struct Local<T>(pub T);

// MISTAKE: neither `Vec` nor the namespace is of this crate.
cgp_namespace! {
    TextNamespace {
        <T> Vec<T>: GreetHello,
    }
}

// MISTAKE: the same for an array.
impl<T, const N: usize> AppNamespace<()> for [T; N] {
    type Delegate = GreetHello;
}

// MISTAKE: the same for a reference.
impl<'a> AppNamespace<()> for &'a str {
    type Delegate = GreetHello;
}

impl<T> AppNamespace<()> for Local<T> {
    type Delegate = GreetHello;
}

fn main() {}
