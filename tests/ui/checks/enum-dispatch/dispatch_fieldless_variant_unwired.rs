//! A `#[derive_dispatch]` enum with a fieldless variant, whose payload the context does not wire.
//!
//! `Msg::Empty` has no fields, so dispatch passes its payload as `Nil`. `App` wires a provider for
//! `Text` alone. `check_components!` on `EncoderComponent: Msg` fails through the dispatch step for
//! `Empty`, and the tool reports the missing `@EncoderComponent.Nil`. The tree's steps below the
//! variant write the payload as `Nil`, as the leaf does. A help says that the variant `Empty` has
//! no fields, so it dispatches its payload as `Nil`, and names `Nil`'s import. The wiring help
//! follows it.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E113

use cgp::core::component::UseDispatch;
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

pub struct App;
delegate_components! {
    App {
        open EncoderComponent;
        @EncoderComponent.Text: EncodeText,
        @EncoderComponent.Msg: UseDispatch,
    }
}
check_components! { App { EncoderComponent: Msg, } }
fn main() {}
