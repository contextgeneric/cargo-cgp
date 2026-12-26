#![feature(prelude_import)]
//! A provider header that names its provider trait through the root of a crate that re-exports the
//! trait alone.
//!
//! The key is public in the crate's module `mints`. rustc calls the root of a crate by the crate's
//! name, "in crate", where another module is "in module". The tool reports the header like one
//! through any other module, with the trait's path beside its key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
impl<__Context__> cgp_test_component_library::Minter<__Context__> for MintGold {
    fn mint(__context__: &__Context__) -> u64 {
        1
    }
}
impl<
    __Context__,
> IsProviderFor<cgp_test_component_library::MinterComponent, __Context__, ()>
for MintGold {}
///Provider `MintGold` for [`Minter`](cgp_test_component_library::Minter).
pub struct MintGold;
fn main() {}
