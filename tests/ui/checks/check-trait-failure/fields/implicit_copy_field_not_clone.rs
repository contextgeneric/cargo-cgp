//! A bare owned `#[implicit]` argument of a field whose type is neither `Copy` nor `Clone`.
//!
//! A bare owned implicit argument reads through `CopyField`, which requires the field's type to be
//! `Copy`. `Handle` is neither `Copy` nor `Clone`, so the provider check fails at `CopyField`'s
//! impl. The tool leads with `[CGP-E131]` on the field `handle`. Its help says to borrow the field
//! as `handle: &Handle`, and it leaves `CloneField` out, since `Handle` is not `Clone`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E131

use cgp::prelude::*;

pub struct Handle {
    pub id: u64,
}

#[cgp_component(Opener)]
pub trait CanOpen {
    fn open(&self) -> u64;
}

#[cgp_impl(new OpenOwned)]
impl Opener {
    fn open(&self, #[implicit] handle: Handle) -> u64 {
        handle.id
    }
}

#[derive(HasField)]
pub struct App {
    pub handle: Handle,
}

delegate_components! {
    App {
        OpenerComponent: OpenOwned,
    }
}

check_components! {
    App {
        OpenerComponent,
    }
}

fn main() {}
