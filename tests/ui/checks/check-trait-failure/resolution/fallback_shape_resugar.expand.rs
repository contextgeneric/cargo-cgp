#![feature(prelude_import)]
//! A diagnostic the resolver *declines* still gets its field lists resugared to CGP's
//! `Struct!`/`Enum!` shapes by the fallback post-processing chain.
//!
//! Each `require::<…>()` call asks for a shape to implement `Needs`, which nothing does. There is
//! no CGP wiring behind it, so the resolver declines and the diagnostic falls through to the text
//! post-processing, the same path `fallback_spine_resugar` pins for a plain list. Each shape takes
//! a different rule of the shared spelling rules: the tuple form `Struct!(u8, u16)` read from
//! `Index<N>` tags, the same form for one field, a named form with a keyword field written
//! `r#type`, and an `Enum!` whose variants take their shortest spellings. There, `Empty` has a
//! `Nil` payload, and the payloads of `Pair(u8, u16)` and `Rect { w: f64 }` are shapes themselves.
//! The shape `Struct!(u8)` in `One` keeps its macro, since `Bare(u8)` holds the `u8` itself. Every
//! rendered shape is the type the call wrote, so it can be copied back into code.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Needs {}
fn require<T: Needs>() {}
fn main() {
    require::<Struct!(u8, u16)>();
    require::<Struct!(u8)>();
    require::<
        Struct! { r#type: u8, name: u16 },
    >();
    require::<
        Enum! { Empty, Pair(u8, u16), Rect { w: f64 }, One(Struct!(u8)), Bare(u8) },
    >();
}
