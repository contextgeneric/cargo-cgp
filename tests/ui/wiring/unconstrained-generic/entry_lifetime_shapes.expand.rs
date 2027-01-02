#![feature(prelude_import)]
//! Entries whose value uses a lifetime that their key does not, beside other parameters.
//!
//! rustc accepts a lifetime that nothing uses, as in `Kiosk`, and rejects one that the entry's
//! value names. The `[CGP-E019]` lists such a lifetime with the types and constants, and its help
//! asks for what each can be replaced by. The compiler prints a reference without its lifetime, so
//! for `Mall` and `Park` the help points at where the entry uses it and does not quote the
//! provider.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::marker::PhantomData;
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
pub struct GreetWith<T>(pub PhantomData<T>);
impl<T, Context> Greeter<Context> for GreetWith<T> {
    fn greet(_context: &Context) {}
}
impl<T, Context> IsProviderFor<GreeterComponent, Context, ()> for GreetWith<T> {}
pub struct GreetMix<'a, T, const N: usize>(pub PhantomData<(&'a (), T)>);
impl<'a, T, const N: usize, Context> Greeter<Context> for GreetMix<'a, T, N> {
    fn greet(_context: &Context) {}
}
impl<'a, T, const N: usize, Context> IsProviderFor<GreeterComponent, Context, ()>
for GreetMix<'a, T, N> {}
pub struct Shop;
impl<'a, T, const N: usize> DelegateComponent<GreeterComponent> for Shop {
    type Delegate = GreetMix<'a, T, N>;
}
impl<
    'a,
    T,
    const N: usize,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Shop
where
    GreetMix<'a, T, N>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct Named<'b>(pub &'b str);
impl<'b, 'a> DelegateComponent<GreeterComponent> for Named<'b> {
    type Delegate = GreetMix<'a, &'b str, 2>;
}
impl<
    'b,
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Named<'b>
where
    GreetMix<'a, &'b str, 2>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct Mall;
impl<'a, 'b> DelegateComponent<GreeterComponent> for Mall {
    type Delegate = GreetWith<(&'a u8, &'b u8)>;
}
impl<
    'a,
    'b,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Mall
where
    GreetWith<
        (&'a u8, &'b u8),
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub struct Park;
impl<'a> DelegateComponent<GreeterComponent> for Park {
    type Delegate = GreetWith<for<'x> fn(&'x u8) -> PhantomData<&'a u8>>;
}
impl<
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Park
where
    GreetWith<
        for<'x> fn(&'x u8) -> PhantomData<&'a u8>,
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CanUsePark<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<'a> __CanUsePark<GreeterComponent, ()> for Park {}
pub struct Kiosk;
impl<'a, T> DelegateComponent<GreeterComponent> for Kiosk {
    type Delegate = GreetWith<T>;
}
impl<
    'a,
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Kiosk
where
    GreetWith<T>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
fn main() {}
