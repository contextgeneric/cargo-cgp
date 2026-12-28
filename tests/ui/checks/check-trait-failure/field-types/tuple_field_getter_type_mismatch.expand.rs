#![feature(prelude_import)]
//! A getter wired to a tuple field of another type.
//!
//! `Pair` wires `HasAge` to its first field through `UseField<Index<0>>`. The getter returns a
//! `u64`, and the field is a `u32`. The tool names the field by its position, with both types.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::UseField;
use cgp::core::field::types::Index;
use cgp::prelude::*;
pub trait HasAge {
    fn age(&self) -> &u64;
}
impl<__Context__> HasAge for __Context__
where
    __Context__: AgeGetter<__Context__>,
{
    fn age(&self) -> &u64 {
        <__Context__ as AgeGetter<__Context__>>::age(self)
    }
}
///Provider trait for [`HasAge`]. A provider imports this trait's component key, [`AgeGetterComponent`], beside it.
pub trait AgeGetter<__Context__>: IsProviderFor<AgeGetterComponent, __Context__, ()> {
    fn age(__context__: &__Context__) -> &u64;
}
impl<__Provider__, __Context__> AgeGetter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AgeGetterComponent>
        + IsProviderFor<AgeGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AgeGetterComponent,
    >>::Delegate: AgeGetter<__Context__>,
{
    fn age(__context__: &__Context__) -> &u64 {
        <<__Provider__ as DelegateComponent<
            AgeGetterComponent,
        >>::Delegate as AgeGetter<__Context__>>::age(__context__)
    }
}
///Component marker for [`HasAge`].
pub struct AgeGetterComponent;
impl<__Context__> AgeGetter<__Context__> for UseContext
where
    __Context__: HasAge,
{
    fn age(__context__: &__Context__) -> &u64 {
        <__Context__ as HasAge>::age(__context__)
    }
}
impl<__Context__> IsProviderFor<AgeGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasAge,
{}
impl<__Context__, __Components__, __Path__> AgeGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: AgeGetter<__Context__>,
{
    fn age(__context__: &__Context__) -> &u64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AgeGetter<__Context__>>::age(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AgeGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AgeGetterComponent, __Context__, ()>
        + AgeGetter<__Context__>,
{}
impl<__Context__> AgeGetter<__Context__> for UseFields
where
    __Context__: HasField<Symbol!("age"), Value = u64>,
{
    fn age(__context__: &__Context__) -> &u64 {
        HasField::get_field(__context__, ::core::marker::PhantomData::<Symbol!("age")>)
    }
}
impl<__Context__> IsProviderFor<AgeGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasField<Symbol!("age"), Value = u64>,
{}
impl<__Context__, __Tag__> AgeGetter<__Context__> for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = u64>,
{
    fn age(__context__: &__Context__) -> &u64 {
        HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>)
    }
}
impl<__Context__, __Tag__> IsProviderFor<AgeGetterComponent, __Context__, ()>
for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = u64>,
{}
impl<__Context__, __Provider__> AgeGetter<__Context__> for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, AgeGetterComponent, Value = u64>,
{
    fn age(__context__: &__Context__) -> &u64 {
        __Provider__::get_field(
            __context__,
            ::core::marker::PhantomData::<AgeGetterComponent>,
        )
    }
}
impl<__Context__, __Provider__> IsProviderFor<AgeGetterComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, AgeGetterComponent, Value = u64>,
{}
pub struct Pair(pub u32, pub String);
impl HasField<Index<0>> for Pair {
    type Value = u32;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
        &self.0
    }
}
impl HasFieldMut<Index<0>> for Pair {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<0>>,
    ) -> &mut Self::Value {
        &mut self.0
    }
}
impl HasField<Index<1>> for Pair {
    type Value = String;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<1>>) -> &Self::Value {
        &self.1
    }
}
impl HasFieldMut<Index<1>> for Pair {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<1>>,
    ) -> &mut Self::Value {
        &mut self.1
    }
}
impl DelegateComponent<AgeGetterComponent> for Pair {
    type Delegate = UseField<Index<0>>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AgeGetterComponent, __Context__, __Params__> for Pair
where
    UseField<Index<0>>: IsProviderFor<AgeGetterComponent, __Context__, __Params__>,
{}
trait __CheckPair<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckPair<AgeGetterComponent, ()> for Pair {}
fn main() {}
