//! A provider for a component whose key is public in a crate that the program does not depend on,
//! beside a type of the program with the name of that key.
//!
//! `cgp_test_crate_b` re-exports `Announcer` from `cgp_test_crate_a` without `AnnouncerComponent`,
//! so the macro takes the program's own `AnnouncerComponent` for the key. The headline names
//! `AnnouncerComponent` as the wrong component and as the right one, and the `help` changes
//! nothing. The output should name the crate of the key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E070
//@aux-build: cgp-test-crate-b

use cgp::prelude::*;
use cgp_test_crate_b::Announcer;

pub struct AnnouncerComponent;

#[cgp_impl(new AnnounceByBell)]
impl Announcer {
    fn announce(&self) -> String {
        "ding".to_owned()
    }
}

fn main() {}
