//! Checks of a type that is no component's key, in tables that one macro of the program writes.
//!
//! The entries of `App` and `Shop` have one place, which is the key in the macro. The tool reports
//! a type there only when each check at the place is of one context, so rustc's two errors stay.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub struct NotAKey;

macro_rules! check_key {
    ($($context:ident),*) => {
        $(
            pub struct $context;

            check_components! {
                $context {
                    NotAKey,
                }
            }
        )*
    };
}

// MISTAKE: `NotAKey` is no component's key.
check_key!(App, Shop);

fn main() {}
