//! A field read through `#[implicit(CloneField)]` whose type is not the argument's.
//!
//! `#[implicit(CloneField)] label: String` reads the `label` field through
//! `CloneField<UseContext>`, whose `ValueGetter::Value` is the field's type. `App` declares
//! `label: u64`, so the projection resolves to `u64` where `String` is required, an `E0271`. The
//! tool names the mismatch on the `Value` of `ValueGetter` on `CloneField`, under `[CGP-E005]`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E116

use cgp::core::field::impls::CloneField;
use cgp::prelude::*;

#[cgp_component(Labeler)]
pub trait CanLabel {
    fn label(&self) -> String;
}

#[cgp_impl(new CloneLabel)]
impl Labeler {
    fn label(&self, #[implicit(CloneField)] label: String) -> String {
        label
    }
}

#[derive(HasField)]
pub struct App {
    pub label: u64,
}

delegate_components! {
    App {
        LabelerComponent: CloneLabel,
    }
}

check_components! {
    App {
        LabelerComponent,
    }
}

fn main() {}
