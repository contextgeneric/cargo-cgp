//! A fieldless variant whose `Nil` provider needs an entry the context lacks.
//!
//! `Msg::Empty` dispatches its `Nil` payload to `EncodeEmpty`, which the context wires. That
//! provider uses `CanTag<u8>`, and `App` opens `TaggerComponent` without an entry for `u8`.
//! `check_components!` on `EncoderComponent: Msg` fails through the step for `Empty` and
//! `EncodeEmpty`, at the missing `@TaggerComponent.u8`. The hops below the step write the payload
//! as `Nil`. The help names only the missing entry, since its path does not end in `Nil`.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E113

use cgp::core::component::UseDispatch;
use cgp::core::field::types::Nil;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dispatch]
pub trait CanEncode<T> {
    fn encode(&self, #[dispatch] value: &T) -> String;
}

#[cgp_component(Tagger)]
pub trait CanTag<T> {
    fn tag(&self) -> T;
}

#[derive(CgpData)]
pub enum Msg {
    Text(Text),
    Empty,
}
pub struct Text(pub String);

#[cgp_impl(new EncodeText)]
impl Encoder<Text> {
    fn encode(&self, value: &Text) -> String {
        value.0.clone()
    }
}

#[cgp_impl(new EncodeEmpty)]
#[uses(CanTag<u8>)]
impl Encoder<Nil> {
    fn encode(&self, _value: &Nil) -> String {
        format!("empty {}", self.tag())
    }
}

pub struct App;
delegate_components! {
    App {
        open { EncoderComponent, TaggerComponent };
        @EncoderComponent.Text: EncodeText,
        @EncoderComponent.Nil: EncodeEmpty,
        @EncoderComponent.Msg: UseDispatch,
    }
}
check_components! { App { EncoderComponent: Msg, } }
fn main() {}
