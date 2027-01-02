#![feature(prelude_import)]
//! A `macro_rules!` macro that writes two calls of one method name, one on the context and one on
//! the parameter `Value`.
//!
//! The two calls share the caret, and rustc reports each of them. The tool prints a `[CGP-E030]`
//! for the call on the context, and leaves rustc's error on `Value`, whichever call the macro
//! writes first.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `get_count` operation.
pub trait GetCount {
    ///The `get_count` operation.
    fn get_count(&self) -> u64;
}
impl<__Context__> GetCount for __Context__
where
    Self: HasField<Symbol!("count"), Value = u64>,
{
    fn get_count(&self) -> u64 {
        let count: &u64 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count
    }
}
macro_rules! both {
    ($first:expr, $second:expr, $method:ident) => {
        $first .$method () + $second .$method ()
    };
}
pub trait CanGreet<Value> {
    fn greet(&self, value: &Value) -> u64;
}
impl<__Context__, Value> CanGreet<Value> for __Context__
where
    __Context__: Greeter<__Context__, Value>,
{
    fn greet(&self, value: &Value) -> u64 {
        <__Context__ as Greeter<__Context__, Value>>::greet(self, value)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<
    __Context__,
    Value,
>: IsProviderFor<GreeterComponent, __Context__, (Value)> {
    fn greet(__context__: &__Context__, value: &Value) -> u64;
}
impl<__Provider__, __Context__, Value> Greeter<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__, Value>,
{
    fn greet(__context__: &__Context__, value: &Value) -> u64 {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__, Value>>::greet(__context__, value)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__, Value> Greeter<__Context__, Value> for UseContext
where
    __Context__: CanGreet<Value>,
{
    fn greet(__context__: &__Context__, value: &Value) -> u64 {
        <__Context__ as CanGreet<Value>>::greet(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<GreeterComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanGreet<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Greeter<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Greeter<__Context__, Value>,
{
    fn greet(__context__: &__Context__, value: &Value) -> u64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as Greeter<__Context__, Value>>::greet(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, (Value)>
        + Greeter<__Context__, Value>,
{}
impl<__Context__, Value> Greeter<__Context__, Value> for GreetContextLast {
    fn greet(__context__: &__Context__, value: &Value) -> u64 {
        value.get_count() + __context__.get_count()
    }
}
impl<__Context__, Value> IsProviderFor<GreeterComponent, __Context__, (Value)>
for GreetContextLast {}
///Provider `GreetContextLast` for [`Greeter`].
pub struct GreetContextLast;
impl<__Context__, Value> Greeter<__Context__, Value> for GreetContextFirst {
    fn greet(__context__: &__Context__, value: &Value) -> u64 {
        __context__.get_count() + value.get_count()
    }
}
impl<__Context__, Value> IsProviderFor<GreeterComponent, __Context__, (Value)>
for GreetContextFirst {}
///Provider `GreetContextFirst` for [`Greeter`].
pub struct GreetContextFirst;
fn main() {}
