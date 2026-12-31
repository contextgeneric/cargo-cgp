//! Clean compile: an `#[async_trait]` method with a default body.
//!
//! The attribute allows the lint on an `async fn` in a trait, and leaves the method and its body as
//! they are, as the expansion shows.

use cgp::prelude::*;

#[async_trait]
pub trait CanFetch {
    async fn fetch(&self) -> u32 {
        1
    }
}

fn main() {}
