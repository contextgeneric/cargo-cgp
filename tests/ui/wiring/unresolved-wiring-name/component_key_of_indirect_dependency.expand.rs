#![feature(prelude_import)]
//! A provider for a component whose key is public in a crate that the program does not depend on,
//! beside a type of the program with the name of that key.
//!
//! `cgp_test_crate_b` re-exports `Announcer` from `cgp_test_crate_a` without `AnnouncerComponent`,
//! so the macro takes the program's own `AnnouncerComponent` for the key. The headline tells the
//! two apart by the crate of the key. No attribute can name that key while the program does not
//! depend on its crate, so there is no `help`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_crate_b::Announcer;
pub struct AnnouncerComponent;
impl<__Context__> Announcer<__Context__> for AnnounceByBell {
    fn announce(__context__: &__Context__) -> String {
        "ding".to_owned()
    }
}
impl<__Context__> IsProviderFor<AnnouncerComponent, __Context__, ()> for AnnounceByBell {}
///Provider `AnnounceByBell` for [`Announcer`].
pub struct AnnounceByBell;
fn main() {}
