#![feature(prelude_import)]
//! A `#[cgp_fn]` body that calls an undeclared trait imported under another name,
//! `GetCount as Counted`.
//!
//! The tool writes the trait by its own name in the header and the help. The module has only
//! `Counted` in scope, so `#[uses(GetCount)]` does not compile there as it stands.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod types {
    use cgp::prelude::*;
    ///The trait for the `get_count` operation.
    pub trait GetCount {
        ///The `get_count` operation.
        fn get_count(&self) -> u64;
    }
    impl<__Context__> GetCount for __Context__
    where
        Self: HasField<Symbol!("count"), Value = u64>,
    {
        fn get_count(&self) -> u64 {
            let count: &u64 = HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("count")>,
            );
            *count
        }
    }
}
use types::GetCount as Counted;
///The trait for the `doubled` operation.
pub trait Doubled {
    ///The `doubled` operation.
    fn doubled(&self) -> u64;
}
impl<__Context__> Doubled for __Context__ {
    fn doubled(&self) -> u64 {
        self.get_count() * 2
    }
}
fn main() {}
