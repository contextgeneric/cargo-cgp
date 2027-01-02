#![feature(prelude_import)]
//! A value converted to a trait object of `DynDispatchEncoder<App>`, where `App` has no entry for
//! the type of the value.
//!
//! `u64` implements `DynDispatchEncoder<App>` only when `App: CanEncode<u64>`, and the table of
//! `App` has no `@EncoderComponent.u64`. The conversion in `main` therefore fails. The tool
//! reports that `RedirectLookup<App, @EncoderComponent>` does not implement `Encoder<u64>`, and
//! lists unrelated impls. Nothing says that the entry is missing. A check of
//! `EncoderComponent: u64` does say so.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;
pub trait CanEncode<Value> {
    fn encode(&self, value: &Value) -> Vec<u8>;
}
impl<__Context__, Value> CanEncode<Value> for __Context__
where
    __Context__: Encoder<__Context__, Value>,
{
    fn encode(&self, value: &Value) -> Vec<u8> {
        <__Context__ as Encoder<__Context__, Value>>::encode(self, value)
    }
}
///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
pub trait Encoder<
    __Context__,
    Value,
>: IsProviderFor<EncoderComponent, __Context__, (Value)> {
    fn encode(__context__: &__Context__, value: &Value) -> Vec<u8>;
}
impl<__Provider__, __Context__, Value> Encoder<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<EncoderComponent>
        + IsProviderFor<EncoderComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        EncoderComponent,
    >>::Delegate: Encoder<__Context__, Value>,
{
    fn encode(__context__: &__Context__, value: &Value) -> Vec<u8> {
        <<__Provider__ as DelegateComponent<
            EncoderComponent,
        >>::Delegate as Encoder<__Context__, Value>>::encode(__context__, value)
    }
}
///Component marker for [`CanEncode`].
pub struct EncoderComponent;
///Dyn-compatible trait for the values that a context can pass to [`CanEncode`]. A context wires [`EncoderComponent`] to `UseDynDispatch` for a pointer to a trait object of it, such as a `Box`.
pub trait DynDispatchEncoder<__Context__> {
    fn dyn_encode(&self, __context__: &__Context__) -> Vec<u8>;
}
impl<__Context__, Value> DynDispatchEncoder<__Context__> for Value
where
    __Context__: CanEncode<Value>,
{
    fn dyn_encode(&self, __context__: &__Context__) -> Vec<u8> {
        <__Context__ as CanEncode<Value>>::encode(__context__, self)
    }
}
impl<__Context__, Value> Encoder<__Context__, Value> for UseContext
where
    __Context__: CanEncode<Value>,
{
    fn encode(__context__: &__Context__, value: &Value) -> Vec<u8> {
        <__Context__ as CanEncode<Value>>::encode(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<EncoderComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanEncode<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Encoder<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Encoder<__Context__, Value>,
{
    fn encode(__context__: &__Context__, value: &Value) -> Vec<u8> {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as Encoder<__Context__, Value>>::encode(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<EncoderComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<EncoderComponent, __Context__, (Value)>
        + Encoder<__Context__, Value>,
{}
impl<__Context__, Value> Encoder<__Context__, Value> for UseDynDispatch
where
    Value: ::core::ops::Deref<Target: DynDispatchEncoder<__Context__>>,
{
    fn encode(__context__: &__Context__, value: &Value) -> Vec<u8> {
        <<Value as ::core::ops::Deref>::Target as DynDispatchEncoder<
            __Context__,
        >>::dyn_encode(::core::ops::Deref::deref(value), __context__)
    }
}
impl<__Context__, Value> IsProviderFor<EncoderComponent, __Context__, (Value)>
for UseDynDispatch
where
    Value: ::core::ops::Deref<Target: DynDispatchEncoder<__Context__>>,
{}
impl<__Context__> Encoder<__Context__, String> for EncodeString {
    fn encode(__context__: &__Context__, value: &String) -> Vec<u8> {
        value.as_bytes().to_vec()
    }
}
impl<__Context__> IsProviderFor<EncoderComponent, __Context__, (String)>
for EncodeString {}
///Provider `EncodeString` for [`Encoder`].
pub struct EncodeString;
pub struct App;
impl DelegateComponent<EncoderComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@EncoderComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<EncoderComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@EncoderComponent),
    >: IsProviderFor<EncoderComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<EncoderComponent, PathCons<String, __Wildcard__>>> for App {
    type Delegate = EncodeString;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<String, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    EncodeString: IsProviderFor<
        PathCons<EncoderComponent, PathCons<String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<EncoderComponent, PathCons<Box<dyn DynDispatchEncoder<App>>, __Wildcard__>>,
> for App {
    type Delegate = UseDynDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<EncoderComponent, PathCons<Box<dyn DynDispatchEncoder<App>>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDynDispatch: IsProviderFor<
        PathCons<
            EncoderComponent,
            PathCons<Box<dyn DynDispatchEncoder<App>>, __Wildcard__>,
        >,
        __Context__,
        __Params__,
    >,
{}
fn main() {
    let _value: Box<dyn DynDispatchEncoder<App>> = Box::new(1u64);
}
