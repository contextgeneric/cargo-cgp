//! A downcast on the remainder that a `let … else` takes out of an earlier downcast.
//!
//! `let Err(remainder) = … else { return; };` binds the remainder through a tuple-variant pattern
//! in a `let` with an `else` block. The data-call anchor types the binding from the pattern's field
//! of the first `downcast`'s output, the extractor of `FooBarBaz` with `Foo` and `Bar` ruled out.
//! The second `downcast` needs `HasExtractor`, which an extractor lacks. The tool leads with
//! ``[CGP-E050] an extractor of `FooBarBaz` does not implement `HasExtractor` ``, with a help to
//! call `downcast_fields`. `downcast_on_remainder` covers the same remainder through `if let`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E126

use cgp::core::field::impls::CanDowncast;
use cgp::prelude::*;

#[derive(Debug, PartialEq, CgpData)]
pub enum FooBar {
    Foo(u64),
    Bar(String),
}

#[derive(Debug, PartialEq, CgpData)]
pub enum FooBarBaz {
    Foo(u64),
    Bar(String),
    Baz(bool),
}

#[derive(Debug, PartialEq, CgpData)]
pub enum Baz {
    Baz(bool),
}

fn main() {
    let Err(remainder) = FooBarBaz::Baz(true).downcast(PhantomData::<FooBar>) else {
        return;
    };
    let _ = remainder.downcast(PhantomData::<Baz>);
}
