#![feature(prelude_import)]
//! A provider with a general impl and one for a local type, which only a bound keeps apart.
//!
//! The general impl takes every `Copy` type, and `Local` is not one, so rustc accepts both impls.
//! The one for `Local` is meant, and it reads the field `name`, which the contexts lack. The two
//! providers differ in the order of their impls alone, and both blocks should name the field. The
//! bound `Local: Copy` is no cause: with it, the two impls would overlap.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}
impl<__Context__, Value> CanShow<Value> for __Context__
where
    __Context__: Shower<__Context__, Value>,
{
    fn show(&self, value: &Value) -> String {
        <__Context__ as Shower<__Context__, Value>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<
    __Context__,
    Value,
>: IsProviderFor<ShowerComponent, __Context__, (Value)> {
    fn show(__context__: &__Context__, value: &Value) -> String;
}
impl<__Provider__, __Context__, Value> Shower<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, Value> Shower<__Context__, Value> for UseContext
where
    __Context__: CanShow<Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <__Context__ as CanShow<Value>>::show(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanShow<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Shower<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (Value)>
        + Shower<__Context__, Value>,
{}
pub struct Local;
pub struct ShowGeneralFirst;
impl<__Context__, Value: Copy> Shower<__Context__, Value> for ShowGeneralFirst {
    fn show(__context__: &__Context__, _value: &Value) -> String {
        "copied".to_owned()
    }
}
impl<__Context__, Value: Copy> IsProviderFor<ShowerComponent, __Context__, (Value)>
for ShowGeneralFirst {}
impl<__Context__> Shower<__Context__, Local> for ShowGeneralFirst
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn show(__context__: &__Context__, _value: &Local) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.to_owned()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (Local)>
for ShowGeneralFirst
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
pub struct ShowLocalFirst;
impl<__Context__> Shower<__Context__, Local> for ShowLocalFirst
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn show(__context__: &__Context__, _value: &Local) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.to_owned()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, (Local)> for ShowLocalFirst
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
impl<__Context__, Value: Copy> Shower<__Context__, Value> for ShowLocalFirst {
    fn show(__context__: &__Context__, _value: &Value) -> String {
        "copied".to_owned()
    }
}
impl<__Context__, Value: Copy> IsProviderFor<ShowerComponent, __Context__, (Value)>
for ShowLocalFirst {}
pub struct AppOne {
    pub port: u16,
}
impl HasField<Symbol!("port")> for AppOne {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for AppOne {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
pub struct AppTwo {
    pub port: u16,
}
impl HasField<Symbol!("port")> for AppTwo {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for AppTwo {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
impl DelegateComponent<ShowerComponent> for AppOne {
    type Delegate = ShowGeneralFirst;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for AppOne
where
    ShowGeneralFirst: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for AppTwo {
    type Delegate = ShowLocalFirst;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for AppTwo
where
    ShowLocalFirst: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckAppOne<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckAppOne<ShowerComponent, Local> for AppOne {}
trait __CheckAppTwo<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckAppTwo<ShowerComponent, Local> for AppTwo {}
fn main() {}
