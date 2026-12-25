//! Whether a program uses CGP.

use cargo_cgp_rustc_handle::{crate_uses_cgp, find_cgp_trait};
use cargo_cgp_rustc_testing::with_tcx;

// Property: a program uses CGP exactly when it names something of CGP's, by `cgp` or by one of its
//   other crates. The compiler is given `cgp` for each of these programs, so a dependency alone
//   does not count.
#[test]
fn a_program_uses_cgp_when_it_names_it() {
    for (program, expected) in [
        ("use cgp::prelude::*; #[cgp_fn] pub fn wave(&self) {}", true),
        ("pub use cgp::core::component::UseContext;", true),
        ("pub trait HasField {} pub struct Symbol;", false),
    ] {
        with_tcx(program, |tcx| {
            assert_eq!(crate_uses_cgp(tcx), Some(expected), "`{program}`");
            let found = find_cgp_trait(tcx, "HasField", "cgp_field");
            assert_eq!(found.is_some(), expected, "`{program}`");
        });
    }
}
