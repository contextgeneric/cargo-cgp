#![feature(prelude_import)]
//! Clean compile: an `#[async_trait]` method with a default body.
//!
//! The attribute allows the lint on an `async fn` in a trait, and leaves the method and its body as
//! they are, as the expansion shows.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
#[allow(async_fn_in_trait)]
pub trait CanFetch {
    async fn fetch(&self) -> u32 {
        1
    }
}
fn main() {}
