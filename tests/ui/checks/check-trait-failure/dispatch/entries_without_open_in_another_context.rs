//! Two contexts without wiring, beside tables whose per-type entries lack
//! `open EncoderComponent;`.
//!
//! `App` and `Store<u8>` wire nothing. `Other` and `Store<u16>` each wire
//! `@EncoderComponent.String` without the `open` statement. The block for `App` has only the `help`
//! to wire the component, since the entries of `Other` do not count. The block for `Store<u8>` also
//! has the `help` to add `open EncoderComponent;` before its entries, which is wrong: the entries
//! of every table of the struct `Store` count, whatever its arguments.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E113

use std::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Encoder)]
pub trait CanEncode<T> {
    fn encode(&self, value: &T) -> String;
}

#[cgp_impl(new EncodeAny)]
impl<T> Encoder<T> {
    fn encode(&self, _value: &T) -> String {
        "value".to_owned()
    }
}

pub struct App;

pub struct Other;

delegate_components! {
    Other {
        @EncoderComponent.String: EncodeAny,
    }
}

pub struct Store<T>(pub PhantomData<T>);

delegate_components! {
    Store<u16> {
        @EncoderComponent.String: EncodeAny,
    }
}

check_components! {
    App {
        EncoderComponent: String,
    }
}

check_components! {
    Store<u8> {
        EncoderComponent: String,
    }
}

fn main() {}
