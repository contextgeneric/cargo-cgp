#![feature(prelude_import)]
//! A call that gives an associated type of a trait with a parameter, beside a misspelled key.
//!
//! The output must show the error on the key alone. `MakerComponent` has a provider that is right.
//! rustc also reports an overflow on `<App as CanMake<u8>>::Output`, which only follows from the
//! key of the component that the provider requires.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanWave {
    fn wave(&self);
}
impl<__Context__> CanWave for __Context__
where
    __Context__: Waver<__Context__>,
{
    fn wave(&self) {
        <__Context__ as Waver<__Context__>>::wave(self)
    }
}
///Provider trait for [`CanWave`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()> {
    fn wave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WaverComponent>
        + IsProviderFor<WaverComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<WaverComponent>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
///Component marker for [`CanWave`].
pub struct WaverComponent;
impl<__Context__> Waver<__Context__> for UseContext
where
    __Context__: CanWave,
{
    fn wave(__context__: &__Context__) {
        <__Context__ as CanWave>::wave(__context__)
    }
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
where
    __Context__: CanWave,
{}
impl<__Context__, __Components__, __Path__> Waver<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
{
    fn wave(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Waver<__Context__>>::wave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WaverComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()> + Waver<__Context__>,
{}
impl<__Context__> Waver<__Context__> for WaveHand {
    fn wave(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for WaveHand {}
///Provider `WaveHand` for [`Waver`].
pub struct WaveHand;
pub trait CanMake<Input> {
    type Output;
    fn make(&self, input: Input) -> Self::Output;
}
impl<__Context__, Input> CanMake<Input> for __Context__
where
    __Context__: Maker<__Context__, Input>,
{
    type Output = <__Context__ as Maker<__Context__, Input>>::Output;
    fn make(&self, input: Input) -> Self::Output {
        <__Context__ as Maker<__Context__, Input>>::make(self, input)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<
    __Context__,
    Input,
>: IsProviderFor<MakerComponent, __Context__, (Input)> {
    type Output;
    fn make(__context__: &__Context__, input: Input) -> Self::Output;
}
impl<__Provider__, __Context__, Input> Maker<__Context__, Input> for __Provider__
where
    __Provider__: DelegateComponent<MakerComponent>
        + IsProviderFor<MakerComponent, __Context__, (Input)>,
    <__Provider__ as DelegateComponent<
        MakerComponent,
    >>::Delegate: Maker<__Context__, Input>,
{
    type Output = <<__Provider__ as DelegateComponent<
        MakerComponent,
    >>::Delegate as Maker<__Context__, Input>>::Output;
    fn make(__context__: &__Context__, input: Input) -> Self::Output {
        <<__Provider__ as DelegateComponent<
            MakerComponent,
        >>::Delegate as Maker<__Context__, Input>>::make(__context__, input)
    }
}
///Component marker for [`CanMake`].
pub struct MakerComponent;
impl<__Context__, Input> Maker<__Context__, Input> for UseContext
where
    __Context__: CanMake<Input>,
{
    type Output = <__Context__ as CanMake<Input>>::Output;
    fn make(__context__: &__Context__, input: Input) -> Self::Output {
        <__Context__ as CanMake<Input>>::make(__context__, input)
    }
}
impl<__Context__, Input> IsProviderFor<MakerComponent, __Context__, (Input)>
for UseContext
where
    __Context__: CanMake<Input>,
{}
impl<__Context__, Input, __Components__, __Path__> Maker<__Context__, Input>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Input)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Input)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate: Maker<__Context__, Input>,
{
    type Output = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate as Maker<__Context__, Input>>::Output;
    fn make(__context__: &__Context__, input: Input) -> Self::Output {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Input)>>::Output,
        >>::Delegate as Maker<__Context__, Input>>::make(__context__, input)
    }
}
impl<
    __Context__,
    Input,
    __Components__,
    __Path__,
> IsProviderFor<MakerComponent, __Context__, (Input)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Input)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Input)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, (Input)>
        + Maker<__Context__, Input>,
{}
impl<__Context__, Input> Maker<__Context__, Input> for MakeByWave
where
    __Context__: CanWave,
{
    type Output = Input;
    fn make(__context__: &__Context__, input: Input) -> Input {
        __context__.wave();
        input
    }
}
impl<__Context__, Input> IsProviderFor<MakerComponent, __Context__, (Input)>
for MakeByWave
where
    __Context__: CanWave,
{}
///Provider `MakeByWave` for [`Maker`].
pub struct MakeByWave;
pub struct App;
impl DelegateComponent<WaverComponen> for App {
    type Delegate = WaveHand;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponen, __Context__, __Params__> for App
where
    WaveHand: IsProviderFor<WaverComponen, __Context__, __Params__>,
{}
impl DelegateComponent<MakerComponent> for App {
    type Delegate = MakeByWave;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<MakerComponent, __Context__, __Params__> for App
where
    MakeByWave: IsProviderFor<MakerComponent, __Context__, __Params__>,
{}
fn main() {
    let _made = App.make(1u8);
}
