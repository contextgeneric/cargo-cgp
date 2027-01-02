#![feature(prelude_import)]
//! A field read through `#[implicit(CloneField)]` whose type is not the argument's.
//!
//! `#[implicit(CloneField)] label: String` reads the `label` field through
//! `CloneField<UseContext>`, whose `ValueGetter::Value` is the field's type. `App` declares
//! `label: u64`. The projection therefore resolves to `u64` where `String` is required, an `E0271`.
//! The tool names the field and both types, under `[CGP-E004]`: field `label` on `App` has type
//! `u64`, but `String` is required.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::CloneField;
use cgp::prelude::*;
pub trait CanLabel {
    fn label(&self) -> String;
}
impl<__Context__> CanLabel for __Context__
where
    __Context__: Labeler<__Context__>,
{
    fn label(&self) -> String {
        <__Context__ as Labeler<__Context__>>::label(self)
    }
}
///Provider trait for [`CanLabel`]. A provider imports this trait's component key, [`LabelerComponent`], beside it.
pub trait Labeler<__Context__>: IsProviderFor<LabelerComponent, __Context__, ()> {
    fn label(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Labeler<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LabelerComponent>
        + IsProviderFor<LabelerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LabelerComponent,
    >>::Delegate: Labeler<__Context__>,
{
    fn label(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            LabelerComponent,
        >>::Delegate as Labeler<__Context__>>::label(__context__)
    }
}
///Component marker for [`CanLabel`].
pub struct LabelerComponent;
impl<__Context__> Labeler<__Context__> for UseContext
where
    __Context__: CanLabel,
{
    fn label(__context__: &__Context__) -> String {
        <__Context__ as CanLabel>::label(__context__)
    }
}
impl<__Context__> IsProviderFor<LabelerComponent, __Context__, ()> for UseContext
where
    __Context__: CanLabel,
{}
impl<__Context__, __Components__, __Path__> Labeler<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Labeler<__Context__>,
{
    fn label(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Labeler<__Context__>>::label(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LabelerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LabelerComponent, __Context__, ()>
        + Labeler<__Context__>,
{}
impl<__Context__> Labeler<__Context__> for CloneLabel
where
    CloneField: ValueGetter<__Context__, Symbol!("label"), Value = String>,
{
    fn label(__context__: &__Context__) -> String {
        let label: String = <CloneField as ValueGetter<
            __Context__,
            Symbol!("label"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        label
    }
}
impl<__Context__> IsProviderFor<LabelerComponent, __Context__, ()> for CloneLabel
where
    CloneField: ValueGetter<__Context__, Symbol!("label"), Value = String>,
{}
///Provider `CloneLabel` for [`Labeler`].
pub struct CloneLabel;
pub struct App {
    pub label: u64,
}
impl HasField<Symbol!("label")> for App {
    type Value = u64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &Self::Value {
        &self.label
    }
}
impl HasFieldMut<Symbol!("label")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &mut Self::Value {
        &mut self.label
    }
}
impl DelegateComponent<LabelerComponent> for App {
    type Delegate = CloneLabel;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LabelerComponent, __Context__, __Params__> for App
where
    CloneLabel: IsProviderFor<LabelerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<LabelerComponent, ()> for App {}
fn main() {}
