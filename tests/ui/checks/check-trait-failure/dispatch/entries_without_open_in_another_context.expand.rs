#![feature(prelude_import)]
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
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::marker::PhantomData;
use cgp::prelude::*;
pub trait CanEncode<T> {
    fn encode(&self, value: &T) -> String;
}
impl<__Context__, T> CanEncode<T> for __Context__
where
    __Context__: Encoder<__Context__, T>,
{
    fn encode(&self, value: &T) -> String {
        __Context__::encode(self, value)
    }
}
///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
pub trait Encoder<__Context__, T>: IsProviderFor<EncoderComponent, __Context__, (T)> {
    fn encode(__context__: &__Context__, value: &T) -> String;
}
impl<__Provider__, __Context__, T> Encoder<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<EncoderComponent>
        + IsProviderFor<EncoderComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate: Encoder<__Context__, T>,
{
    fn encode(__context__: &__Context__, value: &T) -> String {
        <__Provider__ as DelegateComponent<
            EncoderComponent,
        >>::Delegate::encode(__context__, value)
    }
}
///Component marker for [`CanEncode`].
pub struct EncoderComponent;
impl<__Context__, T> Encoder<__Context__, T> for UseContext
where
    __Context__: CanEncode<T>,
{
    fn encode(__context__: &__Context__, value: &T) -> String {
        __Context__::encode(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<EncoderComponent, __Context__, (T)> for UseContext
where
    __Context__: CanEncode<T>,
{}
impl<__Context__, T, __Components__, __Path__> Encoder<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Encoder<__Context__, T>,
{
    fn encode(__context__: &__Context__, value: &T) -> String {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate::encode(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<EncoderComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<EncoderComponent, __Context__, (T)>
        + Encoder<__Context__, T>,
{}
impl<__Context__, T> Encoder<__Context__, T> for EncodeAny {
    fn encode(__context__: &__Context__, _value: &T) -> String {
        "value".to_owned()
    }
}
impl<__Context__, T> IsProviderFor<EncoderComponent, __Context__, (T)> for EncodeAny {}
///Provider `EncodeAny` for [`Encoder`].
pub struct EncodeAny;
pub struct App;
pub struct Other;
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<String, __Wildcard__>>>
for Other {
    type Delegate = EncodeAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<String, __Wildcard__>>,
    __Context__,
    __Params__,
> for Other
where
    EncodeAny: IsProviderFor<
        PathCons<EncoderComponent, PathCons<String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
pub struct Store<T>(pub PhantomData<T>);
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<String, __Wildcard__>>>
for Store<u16> {
    type Delegate = EncodeAny;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<String, __Wildcard__>>,
    __Context__,
    __Params__,
> for Store<u16>
where
    EncodeAny: IsProviderFor<
        PathCons<EncoderComponent, PathCons<String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<EncoderComponent, String> for App {}
trait __CheckStore<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckStore<EncoderComponent, String> for Store<u8> {}
fn main() {}
