//! Foreign types with a parameter registered into foreign namespaces, by a macro and by hand.
//!
//! The parameter is a type, a constant, or a lifetime. Each `[CGP-E022]` names the key with it,
//! apart from the lifetime of a reference, which the compiler leaves out. The impl for `Local<T>`
//! is legal.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).

//@quality: acceptable
//@codes: CGP-E022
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
