#![feature(prelude_import)]
//! A `#[cgp_getter]` component whose owned return is `String`.
//!
//! `#[cgp_getter]` copies an owned return through `copy_value` in the impls that it writes for
//! `UseFields`, `UseField`, and `WithProvider`. `copy_value` requires the declared return type to
//! be `Copy`. `String` is not `Copy`, so rustc reports `String: Copy` at the attribute. The tool
//! reads it as `[CGP-E071]` on the getter `name`, the provider trait's method that those impls
//! write. Its help says to return `&str`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasName {
    fn name(&self) -> String;
}
impl<__Context__> HasName for __Context__
where
    __Context__: NameGetter<__Context__>,
{
    fn name(&self) -> String {
        <__Context__ as NameGetter<__Context__>>::name(self)
    }
}
///Provider trait for [`HasName`]. A provider imports this trait's component key, [`NameGetterComponent`], beside it.
pub trait NameGetter<__Context__>: IsProviderFor<NameGetterComponent, __Context__, ()> {
    fn name(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> NameGetter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NameGetterComponent>
        + IsProviderFor<NameGetterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        NameGetterComponent,
    >>::Delegate: NameGetter<__Context__>,
{
    fn name(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            NameGetterComponent,
        >>::Delegate as NameGetter<__Context__>>::name(__context__)
    }
}
///Component marker for [`HasName`].
pub struct NameGetterComponent;
impl<__Context__> NameGetter<__Context__> for UseContext
where
    __Context__: HasName,
{
    fn name(__context__: &__Context__) -> String {
        <__Context__ as HasName>::name(__context__)
    }
}
impl<__Context__> IsProviderFor<NameGetterComponent, __Context__, ()> for UseContext
where
    __Context__: HasName,
{}
impl<__Context__, __Components__, __Path__> NameGetter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: NameGetter<__Context__>,
{
    fn name(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as NameGetter<__Context__>>::name(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NameGetterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NameGetterComponent, __Context__, ()>
        + NameGetter<__Context__>,
{}
impl<__Context__> NameGetter<__Context__> for UseFields
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(__context__: &__Context__) -> String {
        copy_value(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        )
    }
}
impl<__Context__> IsProviderFor<NameGetterComponent, __Context__, ()> for UseFields
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{}
impl<__Context__, __Tag__> NameGetter<__Context__> for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = String>,
{
    fn name(__context__: &__Context__) -> String {
        copy_value(
            HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
        )
    }
}
impl<__Context__, __Tag__> IsProviderFor<NameGetterComponent, __Context__, ()>
for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = String>,
{}
impl<__Context__, __Provider__> NameGetter<__Context__> for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, NameGetterComponent, Value = String>,
{
    fn name(__context__: &__Context__) -> String {
        copy_value(
            __Provider__::get_field(
                __context__,
                ::core::marker::PhantomData::<NameGetterComponent>,
            ),
        )
    }
}
impl<__Context__, __Provider__> IsProviderFor<NameGetterComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, NameGetterComponent, Value = String>,
{}
fn main() {}
