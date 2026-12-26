//! A field of the wrong type on the source of an `#[implicit]` argument.
//!
//! `#[implicit(in request)] quantity: &u64` reads the field from `request`, whose `quantity` is a
//! `u32`. The tool names the field on `TransferRequest`. The context `App` has a `quantity` of the
//! required type, which the argument does not read.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E112

use cgp::prelude::*;

#[cgp_component(QuantityReader)]
pub trait CanReadQuantity<Request> {
    fn quantity(&self, request: &Request) -> u64;
}

#[cgp_impl(new ReadQuantity)]
impl<Request> QuantityReader<Request> {
    fn quantity(&self, request: &Request, #[implicit(in request)] quantity: &u64) -> u64 {
        *quantity
    }
}

#[derive(HasField)]
pub struct TransferRequest {
    pub quantity: u32,
}

#[derive(HasField)]
pub struct App {
    pub quantity: u64,
}

delegate_components! {
    App {
        QuantityReaderComponent: ReadQuantity,
    }
}

check_components! {
    App {
        QuantityReaderComponent: TransferRequest,
    }
}

fn main() {}
