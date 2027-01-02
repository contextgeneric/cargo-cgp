#![feature(prelude_import)]
//! A `#[cgp_module]` function reads an implicit `max` field that the context lacks, and `main`
//! calls it. The module's blanket impl requires a `CopyField: ValueGetter` predicate for every bare
//! owned implicit argument, whose `UseContext` inner getter requires `HasField`, so the call fails
//! with the `E0599` "method exists but its trait bounds were not satisfied" form. The fix is to
//! give the context the field the module reads.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod limits {
    ///The trait for the `limits` module.
    pub trait Limits {
        ///The `limit` operation.
        fn limit(&self) -> u32;
    }
    impl<__Context__> Limits for __Context__
    where
        CopyField: ValueGetter<Self, Symbol!("max"), Value = u32>,
    {
        fn limit(&self) -> u32 {
            let max: u32 = <CopyField as ValueGetter<
                Self,
                Symbol!("max"),
            >>::get_value(self, ::core::marker::PhantomData);
            max
        }
    }
}
pub use limits::*;
pub struct App;
fn main() {
    let _ = App.limit();
}
