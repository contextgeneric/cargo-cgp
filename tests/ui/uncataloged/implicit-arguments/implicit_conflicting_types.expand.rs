#![feature(prelude_import)]
//! Two methods of one provider reading the same implicit field as two different types.
//!
//! An `E0284` and an `E0282`, both on the provider name; nothing says the methods disagree on the
//! field's type. rustc reports the `E0284` twice, and the tool merges the repeat, which differed
//! only in a note the tool renamed, into the first block.
//!
//! CGP error class: none yet; a mistake in what a macro lowers, outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCount {
    fn small(&self) -> u32;
    fn large(&self) -> u64;
}
impl<__Context__> CanCount for __Context__
where
    __Context__: Counter<__Context__>,
{
    fn small(&self) -> u32 {
        <__Context__ as Counter<__Context__>>::small(self)
    }
    fn large(&self) -> u64 {
        <__Context__ as Counter<__Context__>>::large(self)
    }
}
///Provider trait for [`CanCount`]. A provider imports this trait's component key, [`CounterComponent`], beside it.
pub trait Counter<__Context__>: IsProviderFor<CounterComponent, __Context__, ()> {
    fn small(__context__: &__Context__) -> u32;
    fn large(__context__: &__Context__) -> u64;
}
impl<__Provider__, __Context__> Counter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CounterComponent>
        + IsProviderFor<CounterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CounterComponent,
    >>::Delegate: Counter<__Context__>,
{
    fn small(__context__: &__Context__) -> u32 {
        <<__Provider__ as DelegateComponent<
            CounterComponent,
        >>::Delegate as Counter<__Context__>>::small(__context__)
    }
    fn large(__context__: &__Context__) -> u64 {
        <<__Provider__ as DelegateComponent<
            CounterComponent,
        >>::Delegate as Counter<__Context__>>::large(__context__)
    }
}
///Component marker for [`CanCount`].
pub struct CounterComponent;
impl<__Context__> Counter<__Context__> for UseContext
where
    __Context__: CanCount,
{
    fn small(__context__: &__Context__) -> u32 {
        <__Context__ as CanCount>::small(__context__)
    }
    fn large(__context__: &__Context__) -> u64 {
        <__Context__ as CanCount>::large(__context__)
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for UseContext
where
    __Context__: CanCount,
{}
impl<__Context__, __Components__, __Path__> Counter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Counter<__Context__>,
{
    fn small(__context__: &__Context__) -> u32 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Counter<__Context__>>::small(__context__)
    }
    fn large(__context__: &__Context__) -> u64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Counter<__Context__>>::large(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CounterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CounterComponent, __Context__, ()>
        + Counter<__Context__>,
{}
impl<__Context__> Counter<__Context__> for ReadCount
where
    CopyField: ValueGetter<__Context__, Symbol!("count"), Value = u32>,
    CopyField: ValueGetter<__Context__, Symbol!("count"), Value = u64>,
{
    fn small(__context__: &__Context__) -> u32 {
        let count: u32 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("count"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        count
    }
    fn large(__context__: &__Context__) -> u64 {
        let count: u64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("count"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        count
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for ReadCount
where
    CopyField: ValueGetter<__Context__, Symbol!("count"), Value = u32>,
    CopyField: ValueGetter<__Context__, Symbol!("count"), Value = u64>,
{}
///Provider `ReadCount` for [`Counter`].
pub struct ReadCount;
fn main() {}
