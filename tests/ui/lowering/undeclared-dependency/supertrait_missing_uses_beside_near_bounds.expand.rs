#![feature(prelude_import)]
//! Providers that lack a requirement of their component, and beside it a bound of a type that they
//! write: by the same trait with another argument, by another trait of the same name, by a trait
//! behind the required one, and by a supertrait of the required one.
//!
//! `#[uses]` for the requirement satisfies the supertrait alone, so the `[CGP-E036]` explains that
//! error and drops it. The other three stay as rustc wrote them, on the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait TagFor<Item> {
    fn tag(&self) -> u8;
}
pub struct Tagged<T: TagFor<u8>>(pub T);
pub trait CanMakeTag: TagFor<u32> {
    type Output;
    fn make_tag(&self);
}
impl<__Context__> CanMakeTag for __Context__
where
    __Context__: TagFor<u32>,
    __Context__: TagMaker<__Context__>,
{
    type Output = <__Context__ as TagMaker<__Context__>>::Output;
    fn make_tag(&self) {
        <__Context__ as TagMaker<__Context__>>::make_tag(self)
    }
}
///Provider trait for [`CanMakeTag`]. A provider imports this trait's component key, [`TagMakerComponent`], beside it.
pub trait TagMaker<__Context__>: IsProviderFor<TagMakerComponent, __Context__, ()>
where
    __Context__: TagFor<u32>,
{
    type Output;
    fn make_tag(__context__: &__Context__);
}
impl<__Provider__, __Context__> TagMaker<__Context__> for __Provider__
where
    __Context__: TagFor<u32>,
    __Provider__: DelegateComponent<TagMakerComponent>
        + IsProviderFor<TagMakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        TagMakerComponent,
    >>::Delegate: TagMaker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        TagMakerComponent,
    >>::Delegate as TagMaker<__Context__>>::Output;
    fn make_tag(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            TagMakerComponent,
        >>::Delegate as TagMaker<__Context__>>::make_tag(__context__)
    }
}
///Component marker for [`CanMakeTag`].
pub struct TagMakerComponent;
impl<__Context__> TagMaker<__Context__> for UseContext
where
    __Context__: TagFor<u32>,
    __Context__: CanMakeTag,
{
    type Output = <__Context__ as CanMakeTag>::Output;
    fn make_tag(__context__: &__Context__) {
        <__Context__ as CanMakeTag>::make_tag(__context__)
    }
}
impl<__Context__> IsProviderFor<TagMakerComponent, __Context__, ()> for UseContext
where
    __Context__: TagFor<u32>,
    __Context__: CanMakeTag,
{}
impl<__Context__, __Components__, __Path__> TagMaker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<u32>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: TagMaker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as TagMaker<__Context__>>::Output;
    fn make_tag(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as TagMaker<__Context__>>::make_tag(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<TagMakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<u32>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<TagMakerComponent, __Context__, ()>
        + TagMaker<__Context__>,
{}
impl<__Context__> TagMaker<__Context__> for MakeTagged {
    type Output = Tagged<__Context__>;
    fn make_tag(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<TagMakerComponent, __Context__, ()> for MakeTagged {}
///Provider `MakeTagged` for [`TagMaker`].
pub struct MakeTagged;
pub mod first {
    pub trait HasLabel {
        fn label(&self) -> u8;
    }
}
pub mod second {
    pub trait HasLabel {
        fn label(&self) -> u8;
    }
}
pub struct Labelled<T: second::HasLabel>(pub T);
pub trait CanMakeLabel: first::HasLabel {
    type Output;
    fn make_label(&self);
}
impl<__Context__> CanMakeLabel for __Context__
where
    __Context__: first::HasLabel,
    __Context__: LabelMaker<__Context__>,
{
    type Output = <__Context__ as LabelMaker<__Context__>>::Output;
    fn make_label(&self) {
        <__Context__ as LabelMaker<__Context__>>::make_label(self)
    }
}
///Provider trait for [`CanMakeLabel`]. A provider imports this trait's component key, [`LabelMakerComponent`], beside it.
pub trait LabelMaker<__Context__>: IsProviderFor<LabelMakerComponent, __Context__, ()>
where
    __Context__: first::HasLabel,
{
    type Output;
    fn make_label(__context__: &__Context__);
}
impl<__Provider__, __Context__> LabelMaker<__Context__> for __Provider__
where
    __Context__: first::HasLabel,
    __Provider__: DelegateComponent<LabelMakerComponent>
        + IsProviderFor<LabelMakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LabelMakerComponent,
    >>::Delegate: LabelMaker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        LabelMakerComponent,
    >>::Delegate as LabelMaker<__Context__>>::Output;
    fn make_label(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            LabelMakerComponent,
        >>::Delegate as LabelMaker<__Context__>>::make_label(__context__)
    }
}
///Component marker for [`CanMakeLabel`].
pub struct LabelMakerComponent;
impl<__Context__> LabelMaker<__Context__> for UseContext
where
    __Context__: first::HasLabel,
    __Context__: CanMakeLabel,
{
    type Output = <__Context__ as CanMakeLabel>::Output;
    fn make_label(__context__: &__Context__) {
        <__Context__ as CanMakeLabel>::make_label(__context__)
    }
}
impl<__Context__> IsProviderFor<LabelMakerComponent, __Context__, ()> for UseContext
where
    __Context__: first::HasLabel,
    __Context__: CanMakeLabel,
{}
impl<__Context__, __Components__, __Path__> LabelMaker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: first::HasLabel,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: LabelMaker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as LabelMaker<__Context__>>::Output;
    fn make_label(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as LabelMaker<__Context__>>::make_label(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LabelMakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: first::HasLabel,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LabelMakerComponent, __Context__, ()>
        + LabelMaker<__Context__>,
{}
impl<__Context__> LabelMaker<__Context__> for MakeLabelled {
    type Output = Labelled<__Context__>;
    fn make_label(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<LabelMakerComponent, __Context__, ()> for MakeLabelled {}
///Provider `MakeLabelled` for [`LabelMaker`].
pub struct MakeLabelled;
pub trait HasName {
    fn name(&self) -> &str;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
///The trait for the `describe` operation.
pub trait Describe {
    ///The `describe` operation.
    fn describe(&self) -> bool;
}
impl<__Context__> Describe for __Context__
where
    Self: HasName,
{
    fn describe(&self) -> bool {
        self.name().is_empty()
    }
}
pub struct Named<T: HasName>(pub T);
pub trait CanMakeName: Describe {
    type Output;
    fn make_name(&self);
}
impl<__Context__> CanMakeName for __Context__
where
    __Context__: Describe,
    __Context__: NameMaker<__Context__>,
{
    type Output = <__Context__ as NameMaker<__Context__>>::Output;
    fn make_name(&self) {
        <__Context__ as NameMaker<__Context__>>::make_name(self)
    }
}
///Provider trait for [`CanMakeName`]. A provider imports this trait's component key, [`NameMakerComponent`], beside it.
pub trait NameMaker<__Context__>: IsProviderFor<NameMakerComponent, __Context__, ()>
where
    __Context__: Describe,
{
    type Output;
    fn make_name(__context__: &__Context__);
}
impl<__Provider__, __Context__> NameMaker<__Context__> for __Provider__
where
    __Context__: Describe,
    __Provider__: DelegateComponent<NameMakerComponent>
        + IsProviderFor<NameMakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        NameMakerComponent,
    >>::Delegate: NameMaker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        NameMakerComponent,
    >>::Delegate as NameMaker<__Context__>>::Output;
    fn make_name(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            NameMakerComponent,
        >>::Delegate as NameMaker<__Context__>>::make_name(__context__)
    }
}
///Component marker for [`CanMakeName`].
pub struct NameMakerComponent;
impl<__Context__> NameMaker<__Context__> for UseContext
where
    __Context__: Describe,
    __Context__: CanMakeName,
{
    type Output = <__Context__ as CanMakeName>::Output;
    fn make_name(__context__: &__Context__) {
        <__Context__ as CanMakeName>::make_name(__context__)
    }
}
impl<__Context__> IsProviderFor<NameMakerComponent, __Context__, ()> for UseContext
where
    __Context__: Describe,
    __Context__: CanMakeName,
{}
impl<__Context__, __Components__, __Path__> NameMaker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Describe,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: NameMaker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as NameMaker<__Context__>>::Output;
    fn make_name(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as NameMaker<__Context__>>::make_name(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NameMakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: Describe,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NameMakerComponent, __Context__, ()>
        + NameMaker<__Context__>,
{}
impl<__Context__> NameMaker<__Context__> for MakeNamed {
    type Output = Named<__Context__>;
    fn make_name(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<NameMakerComponent, __Context__, ()> for MakeNamed {}
///Provider `MakeNamed` for [`NameMaker`].
pub struct MakeNamed;
pub trait HasBase {
    fn base(&self) -> u8;
}
pub trait HasMore: HasBase {
    fn more(&self) -> u8;
}
pub struct Based<T: HasBase>(pub T);
pub trait CanMakeBase: HasMore {
    type Output;
    fn make_base(&self);
}
impl<__Context__> CanMakeBase for __Context__
where
    __Context__: HasMore,
    __Context__: BaseMaker<__Context__>,
{
    type Output = <__Context__ as BaseMaker<__Context__>>::Output;
    fn make_base(&self) {
        <__Context__ as BaseMaker<__Context__>>::make_base(self)
    }
}
///Provider trait for [`CanMakeBase`]. A provider imports this trait's component key, [`BaseMakerComponent`], beside it.
pub trait BaseMaker<__Context__>: IsProviderFor<BaseMakerComponent, __Context__, ()>
where
    __Context__: HasMore,
{
    type Output;
    fn make_base(__context__: &__Context__);
}
impl<__Provider__, __Context__> BaseMaker<__Context__> for __Provider__
where
    __Context__: HasMore,
    __Provider__: DelegateComponent<BaseMakerComponent>
        + IsProviderFor<BaseMakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        BaseMakerComponent,
    >>::Delegate: BaseMaker<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        BaseMakerComponent,
    >>::Delegate as BaseMaker<__Context__>>::Output;
    fn make_base(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            BaseMakerComponent,
        >>::Delegate as BaseMaker<__Context__>>::make_base(__context__)
    }
}
///Component marker for [`CanMakeBase`].
pub struct BaseMakerComponent;
impl<__Context__> BaseMaker<__Context__> for UseContext
where
    __Context__: HasMore,
    __Context__: CanMakeBase,
{
    type Output = <__Context__ as CanMakeBase>::Output;
    fn make_base(__context__: &__Context__) {
        <__Context__ as CanMakeBase>::make_base(__context__)
    }
}
impl<__Context__> IsProviderFor<BaseMakerComponent, __Context__, ()> for UseContext
where
    __Context__: HasMore,
    __Context__: CanMakeBase,
{}
impl<__Context__, __Components__, __Path__> BaseMaker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasMore,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: BaseMaker<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as BaseMaker<__Context__>>::Output;
    fn make_base(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as BaseMaker<__Context__>>::make_base(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BaseMakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasMore,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BaseMakerComponent, __Context__, ()>
        + BaseMaker<__Context__>,
{}
impl<__Context__> BaseMaker<__Context__> for MakeBased {
    type Output = Based<__Context__>;
    fn make_base(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<BaseMakerComponent, __Context__, ()> for MakeBased {}
///Provider `MakeBased` for [`BaseMaker`].
pub struct MakeBased;
fn main() {}
