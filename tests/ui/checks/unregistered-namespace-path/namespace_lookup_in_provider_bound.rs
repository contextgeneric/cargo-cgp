//! A provider that requires a namespace entry of its context by a bound of its own.
//!
//! `EncodeEmpty` looks its label up in `DefaultNamespace`, at `@app.EmptyLabel.Nil`, which nothing
//! registers. `App` wires `@App.EmptyLabel.Nil`, a near miss that would not meet the bound under
//! the right name either, since an entry of `App` is none of the namespace. The tool states the
//! bound below the dispatch of `Msg::Empty`, a variant without fields, and offers no wiring. The
//! `Nil` of the path reads as `Product![]`, as an empty list does in any stated bound.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E117

use cgp::core::component::UseDispatch;
use cgp::core::field::types::Nil;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dispatch]
pub trait CanEncode<T> {
    fn encode(&self, #[dispatch] value: &T) -> String;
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

pub struct EmptyLabel;

#[cgp_impl(new EncodeEmpty)]
impl Encoder<Nil>
where
    Path!(@app.EmptyLabel.Nil): DefaultNamespace<Self>,
{
    fn encode(&self, _value: &Nil) -> String {
        "empty".to_owned()
    }
}

pub struct App;
delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Text: EncodeText,
        @EncoderComponent.Nil: EncodeEmpty,
        @EncoderComponent.Msg: UseDispatch,
        @App.EmptyLabel.Nil: EncodeEmpty,
    }
}

check_components! {
    App {
        EncoderComponent: Msg,
    }
}

fn main() {}
