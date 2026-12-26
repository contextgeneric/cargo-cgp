//! Two orphan registrations that one macro call of the program writes at one place.
//!
//! rustc gives an `E0117` for each, which names its key in a label alone. The tool takes the first
//! impl there for both errors, and drops the second as a repeat. The one on `u16` shows once the
//! other is fixed.
//!
//! CGP error class: orphan-rule violation (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/orphan-rule.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@aux-build: cgp-test-crate-a
//@quality: usability
//@codes: CGP-E022

use cgp_test_crate_a::{AppNamespace, GreetHello};

macro_rules! register {
    ($($key:ty),*) => {
        $(
            impl AppNamespace<()> for $key {
                type Delegate = GreetHello;
            }
        )*
    };
}

// MISTAKE: neither the keys nor the namespace are of this crate.
register!(u8, u16);

fn main() {}
