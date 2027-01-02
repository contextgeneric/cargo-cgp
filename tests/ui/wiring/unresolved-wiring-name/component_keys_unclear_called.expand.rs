#![feature(prelude_import)]
//! Wiring keys that only point at a component, on contexts that are then called.
//!
//! `Person` wires `CanGreetComponent`, guessed from the consumer trait `CanGreet`, whose component
//! is `GreeterComponent`. That key is `[CGP-E042]`. `Robot` wires `WaverComponent`, which the
//! modules `left` and `right` each define and nothing imports, so the key keeps rustc's `E0425`
//! with both imports. Each call overflows (`E0275`) only because the entry has no key, so the tool
//! drops the error for each component that the key can mean.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub mod left {
    use cgp::prelude::*;
    pub trait CanWaveLeft {
        fn wave_left(&self);
    }
    impl<__Context__> CanWaveLeft for __Context__
    where
        __Context__: Waver<__Context__>,
    {
        fn wave_left(&self) {
            <__Context__ as Waver<__Context__>>::wave_left(self)
        }
    }
    ///Provider trait for [`CanWaveLeft`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
    pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()> {
        fn wave_left(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<WaverComponent>
            + IsProviderFor<WaverComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate: Waver<__Context__>,
    {
        fn wave_left(__context__: &__Context__) {
            <<__Provider__ as DelegateComponent<
                WaverComponent,
            >>::Delegate as Waver<__Context__>>::wave_left(__context__)
        }
    }
    ///Component marker for [`CanWaveLeft`].
    pub struct WaverComponent;
    impl<__Context__> Waver<__Context__> for UseContext
    where
        __Context__: CanWaveLeft,
    {
        fn wave_left(__context__: &__Context__) {
            <__Context__ as CanWaveLeft>::wave_left(__context__)
        }
    }
    impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
    where
        __Context__: CanWaveLeft,
    {}
    impl<__Context__, __Components__, __Path__> Waver<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
    {
        fn wave_left(__context__: &__Context__) {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Waver<__Context__>>::wave_left(__context__)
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
        >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()>
            + Waver<__Context__>,
    {}
    impl<__Context__> Waver<__Context__> for WaveLeft {
        fn wave_left(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for WaveLeft {}
    ///Provider `WaveLeft` for [`Waver`].
    pub struct WaveLeft;
}
pub mod right {
    use cgp::prelude::*;
    pub trait CanWaveRight {
        fn wave_right(&self);
    }
    impl<__Context__> CanWaveRight for __Context__
    where
        __Context__: Waver<__Context__>,
    {
        fn wave_right(&self) {
            <__Context__ as Waver<__Context__>>::wave_right(self)
        }
    }
    ///Provider trait for [`CanWaveRight`]. A provider imports this trait's component key, [`WaverComponent`], beside it.
    pub trait Waver<__Context__>: IsProviderFor<WaverComponent, __Context__, ()> {
        fn wave_right(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Waver<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<WaverComponent>
            + IsProviderFor<WaverComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            WaverComponent,
        >>::Delegate: Waver<__Context__>,
    {
        fn wave_right(__context__: &__Context__) {
            <<__Provider__ as DelegateComponent<
                WaverComponent,
            >>::Delegate as Waver<__Context__>>::wave_right(__context__)
        }
    }
    ///Component marker for [`CanWaveRight`].
    pub struct WaverComponent;
    impl<__Context__> Waver<__Context__> for UseContext
    where
        __Context__: CanWaveRight,
    {
        fn wave_right(__context__: &__Context__) {
            <__Context__ as CanWaveRight>::wave_right(__context__)
        }
    }
    impl<__Context__> IsProviderFor<WaverComponent, __Context__, ()> for UseContext
    where
        __Context__: CanWaveRight,
    {}
    impl<__Context__, __Components__, __Path__> Waver<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Waver<__Context__>,
    {
        fn wave_right(__context__: &__Context__) {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Waver<__Context__>>::wave_right(__context__)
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
        >>::Delegate: IsProviderFor<WaverComponent, __Context__, ()>
            + Waver<__Context__>,
    {}
}
pub struct Person;
impl DelegateComponent<CanGreetComponent> for Person {
    type Delegate = GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CanGreetComponent, __Context__, __Params__> for Person
where
    GreetHello: IsProviderFor<CanGreetComponent, __Context__, __Params__>,
{}
pub struct Robot;
impl DelegateComponent<WaverComponent> for Robot {
    type Delegate = left::WaveLeft;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WaverComponent, __Context__, __Params__> for Robot
where
    left::WaveLeft: IsProviderFor<WaverComponent, __Context__, __Params__>,
{}
fn main() {
    use left::CanWaveLeft;
    use right::CanWaveRight;
    Person.greet();
    Robot.wave_left();
    Robot.wave_right();
}
