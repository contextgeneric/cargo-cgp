//! A `#[cgp_auto_dispatch]` async method whose future a caller needs `Send`, while one payload's
//! future holds an `Rc` across an `.await`.
//!
//! The macro returns the future of each variant's payload, so the future is `Send` only when every
//! payload's is. On the pinned nightly, rustc's `E0277` says only that `impl Future<Output = u32>`
//! cannot be sent. Its notes point at the `#[cgp_auto_dispatch]` attribute and name neither
//! `Square` nor the `Rc`. The tool passes the error through with rustc's suggestion to remove the
//! `.fetch()` call, which would change the program.
//!
//! CGP error class: none yet; a mistake a `cgp` macro mishandles.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: none

use std::rc::Rc;

use cgp::prelude::*;
pub struct Circle;
pub struct Square;
#[cgp_auto_dispatch]
#[async_trait]
pub trait CanFetch {
    async fn fetch(&self) -> u32;
}
async fn tick() {}
impl CanFetch for Circle {
    async fn fetch(&self) -> u32 {
        1
    }
}
impl CanFetch for Square {
    async fn fetch(&self) -> u32 {
        let r = Rc::new(2);
        tick().await;
        *r
    }
}
#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}
fn spawn<F: core::future::Future + Send>(_: F) {}
fn main() {
    let s = Shape::Circle(Circle);
    spawn(s.fetch());
}
