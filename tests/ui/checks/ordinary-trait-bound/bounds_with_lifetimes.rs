//! Providers whose bounds name lifetimes, on types that lack the trait.
//!
//! Each headline names the bound as the provider's error does, with its lifetimes, and the note
//! does not repeat it. `Dynamic` shows the trait object without the `'static` that rustc adds, and
//! `Exported` keeps the path that the trait gives itself. The two components of `Pair` lack one
//! bound, so both name it.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

pub trait Shown {}

pub trait ShownWith<'a> {}

#[diagnostic::on_unimplemented(
    message = "the trait bound `{Self}: export::Exportable` is not satisfied"
)]
pub trait Exportable {}

pub struct Wrap<'a, Value>(pub &'a Value);

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_component(Nodder)]
pub trait CanNod {
    fn nod(&self);
}

#[cgp_impl(new WaveStatic<Value>)]
impl<Value: 'static> Waver
where
    &'static Value: Shown,
{
    fn wave(&self) {}
}

#[cgp_impl(new WaveWrap<Value>)]
impl<Value: 'static> Waver
where
    Wrap<'static, Value>: Shown,
{
    fn wave(&self) {}
}

#[cgp_impl(new WaveEveryWrap<Value>)]
impl<Value: 'static> Waver
where
    for<'x> Wrap<'x, Value>: Shown,
{
    fn wave(&self) {}
}

#[cgp_impl(new WaveEvery<Value>)]
impl<Value> Waver
where
    for<'x> &'x Value: Shown,
{
    fn wave(&self) {}
}

#[cgp_impl(new WaveWith<Value>)]
impl<Value> Waver
where
    Value: ShownWith<'static>,
{
    fn wave(&self) {}
}

#[cgp_impl(new WaveDynamic<Value>)]
impl<Value: 'static> Waver
where
    Box<dyn Fn(Value) -> u8>: Shown,
{
    fn wave(&self) {}
}

#[cgp_impl(new WaveExported<Value>)]
impl<Value> Waver
where
    Value: Exportable,
{
    fn wave(&self) {}
}

#[cgp_impl(new NodStatic<Value>)]
impl<Value: 'static> Nodder
where
    &'static Value: Shown,
{
    fn nod(&self) {}
}

pub struct Static;
pub struct Wrapped;
pub struct EveryWrap;
pub struct Every;
pub struct With;
pub struct Dynamic;
pub struct Exported;
pub struct Pair;

delegate_components! { Static { WaverComponent: WaveStatic<u8> } }
delegate_components! { Wrapped { WaverComponent: WaveWrap<u8> } }
delegate_components! { EveryWrap { WaverComponent: WaveEveryWrap<u8> } }
delegate_components! { Every { WaverComponent: WaveEvery<u8> } }
delegate_components! { With { WaverComponent: WaveWith<u8> } }
delegate_components! { Dynamic { WaverComponent: WaveDynamic<u8> } }
delegate_components! { Exported { WaverComponent: WaveExported<u8> } }

delegate_components! {
    Pair {
        WaverComponent: WaveStatic<u8>,
        NodderComponent: NodStatic<u8>,
    }
}

check_components! { Static { WaverComponent } }
check_components! { Wrapped { WaverComponent } }
check_components! { EveryWrap { WaverComponent } }
check_components! { Every { WaverComponent } }
check_components! { With { WaverComponent } }
check_components! { Dynamic { WaverComponent } }
check_components! { Exported { WaverComponent } }
check_components! { Pair { WaverComponent, NodderComponent } }

fn main() {}
