//! Two entries of one check table whose types share a name, and neither is a component's key.
//!
//! Each entry gets its own `[CGP-E062]`, which names its type by a path, as the compiler does where
//! two types share a name. By the name alone, the two errors would read alike, and the second one
//! would pass for a repeat of the first.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E062

use cgp::prelude::*;

pub mod shapes {
    pub struct Area;
}

pub mod regions {
    pub struct Area;
}

pub struct App;

// MISTAKE: neither `Area` is a component's key.
check_components! {
    App {
        shapes::Area,
        regions::Area,
    }
}

fn main() {}
