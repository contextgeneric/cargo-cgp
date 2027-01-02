#![feature(prelude_import)]
//! A missing field that one provider requires through two getters of one name, from two modules,
//! which give the field two types.
//!
//! `DescribeHeight` needs `metric::HasHeight`, whose `height` is an `f64`, and
//! `imperial::HasHeight`, whose `height` is a `u32`. `Person` has no `height` field. The chain has
//! a step for each getter, named with its module, and both end at one cause. The routes require
//! different types, so the `help` names none.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod metric {
    use cgp::prelude::*;
    pub trait HasHeight {
        fn height(&self) -> &f64;
    }
    impl<__Context__> HasHeight for __Context__
    where
        __Context__: HasField<Symbol!("height"), Value = f64>,
    {
        fn height(&self) -> &f64 {
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("height")>)
        }
    }
}
pub mod imperial {
    use cgp::prelude::*;
    pub trait HasHeight {
        fn height(&self) -> &u32;
    }
    impl<__Context__> HasHeight for __Context__
    where
        __Context__: HasField<Symbol!("height"), Value = u32>,
    {
        fn height(&self) -> &u32 {
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("height")>)
        }
    }
}
pub trait CanDescribeHeight {
    fn describe_height(&self) -> String;
}
impl<__Context__> CanDescribeHeight for __Context__
where
    __Context__: HeightDescriber<__Context__>,
{
    fn describe_height(&self) -> String {
        <__Context__ as HeightDescriber<__Context__>>::describe_height(self)
    }
}
///Provider trait for [`CanDescribeHeight`]. A provider imports this trait's component key, [`HeightDescriberComponent`], beside it.
pub trait HeightDescriber<
    __Context__,
>: IsProviderFor<HeightDescriberComponent, __Context__, ()> {
    fn describe_height(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> HeightDescriber<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<HeightDescriberComponent>
        + IsProviderFor<HeightDescriberComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        HeightDescriberComponent,
    >>::Delegate: HeightDescriber<__Context__>,
{
    fn describe_height(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            HeightDescriberComponent,
        >>::Delegate as HeightDescriber<__Context__>>::describe_height(__context__)
    }
}
///Component marker for [`CanDescribeHeight`].
pub struct HeightDescriberComponent;
impl<__Context__> HeightDescriber<__Context__> for UseContext
where
    __Context__: CanDescribeHeight,
{
    fn describe_height(__context__: &__Context__) -> String {
        <__Context__ as CanDescribeHeight>::describe_height(__context__)
    }
}
impl<__Context__> IsProviderFor<HeightDescriberComponent, __Context__, ()> for UseContext
where
    __Context__: CanDescribeHeight,
{}
impl<__Context__, __Components__, __Path__> HeightDescriber<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: HeightDescriber<__Context__>,
{
    fn describe_height(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as HeightDescriber<__Context__>>::describe_height(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<HeightDescriberComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<HeightDescriberComponent, __Context__, ()>
        + HeightDescriber<__Context__>,
{}
impl<__Context__> HeightDescriber<__Context__> for DescribeHeight
where
    __Context__: metric::HasHeight + imperial::HasHeight,
{
    fn describe_height(__context__: &__Context__) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(
                format_args!(
                    "{0} m, or {1} in", metric::HasHeight::height(__context__),
                    imperial::HasHeight::height(__context__)
                ),
            )
        })
    }
}
impl<__Context__> IsProviderFor<HeightDescriberComponent, __Context__, ()>
for DescribeHeight
where
    __Context__: metric::HasHeight + imperial::HasHeight,
{}
///Provider `DescribeHeight` for [`HeightDescriber`].
pub struct DescribeHeight;
pub struct Person {
    pub name: String,
}
impl HasField<Symbol!("name")> for Person {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Person {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl DelegateComponent<HeightDescriberComponent> for Person {
    type Delegate = DescribeHeight;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<HeightDescriberComponent, __Context__, __Params__> for Person
where
    DescribeHeight: IsProviderFor<HeightDescriberComponent, __Context__, __Params__>,
{}
trait __CheckPerson<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckPerson<HeightDescriberComponent, ()> for Person {}
fn main() {}
