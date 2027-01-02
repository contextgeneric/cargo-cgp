//! Entries without `open`, for a component and an abstract type that a glob import brings in.
//!
//! `App` wires `@GraderComponent.Essay` and `@MarkTypeProviderComponent.Essay`. Both keys come from
//! another crate, whose module `grades` is imported with a glob. The components reach the entries
//! only through the redirect that `open` adds, so no lookup reaches them. After a glob import, the
//! compiler prints each key with its path, so the printed key differs from the component's name.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@aux-build: cgp-test-component-library
//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::prelude::*;
use cgp_test_component_library::grades::*;

pub struct Essay;

#[cgp_impl(new GradeByLength)]
impl Grader<Essay> {
    fn grade(&self, _item: &Essay) -> u8 {
        0
    }
}

pub struct App;
delegate_components! {
    App {
        @GraderComponent.Essay: GradeByLength,
        @MarkTypeProviderComponent.Essay: UseType<u8>,
    }
}
check_components! {
    App {
        GraderComponent: Essay,
        MarkTypeProviderComponent: Essay,
    }
}
fn main() {}
