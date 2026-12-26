#![feature(prelude_import)]
//! A provider that reads a field by a tag of the program's own, whose type is not the one that it
//! requires.
//!
//! `App` implements `HasField` by hand for the tag `Volume`, with a `u32`, and `GreetByVolume`
//! requires a `u64` there. The tag spells no name, so the tool takes the requirement for an
//! ordinary bound. It says that `App: HasField<Volume>` is not satisfied, although `App` implements
//! it, and drops both types, which rustc's error states.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasField;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> u64;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u64 {
        __Context__::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u64;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u64 {
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> u64 {
        __Context__::greet(__context__)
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
    fn greet(__context__: &__Context__) -> u64 {
        <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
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
pub struct Volume;
impl<__Context__> Greeter<__Context__> for GreetByVolume
where
    __Context__: HasField<Volume, Value = u64>,
{
    fn greet(__context__: &__Context__) -> u64 {
        *__context__.get_field(PhantomData::<Volume>)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByVolume
where
    __Context__: HasField<Volume, Value = u64>,
{}
///Provider `GreetByVolume` for [`Greeter`].
pub struct GreetByVolume;
pub struct App {
    pub volume: u32,
}
impl HasField<Volume> for App {
    type Value = u32;
    fn get_field(&self, _tag: PhantomData<Volume>) -> &u32 {
        &self.volume
    }
}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetByVolume;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetByVolume: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
fn main() {}
