//! A field read through `#[implicit(CloneField)]` whose type is not `Clone`.
//!
//! `#[implicit(CloneField)] handle: Handle` reads the `handle` field through
//! `CloneField<UseContext>`, whose `ValueGetter` impl requires the field's type to be `Clone`.
//! `Handle` is not `Clone`, so the provider check fails at `CloneField`'s impl. The tool names the
//! `Handle: Clone` bound below that impl's `ValueGetter` hop, as `[CGP-E117]`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E104 CGP-E117

use cgp::core::field::impls::CloneField;
use cgp::prelude::*;

pub struct Handle;

#[cgp_component(Opener)]
pub trait CanOpen {
    fn open(&self) -> bool;
}

#[cgp_impl(new OpenCloned)]
impl Opener {
    fn open(&self, #[implicit(CloneField)] handle: Handle) -> bool {
        let _ = handle;
        true
    }
}

#[derive(HasField)]
pub struct App {
    pub handle: Handle,
}

delegate_components! {
    App {
        OpenerComponent: OpenCloned,
    }
}

check_components! {
    App {
        OpenerComponent,
    }
}

fn main() {}
