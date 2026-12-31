#![feature(prelude_import)]
//! A builder step whose source calls a provider that reads a field the partial record lacks.
//!
//! `LabelFromName` reads the context's `name` field. The step runs before `name` is built, so the
//! provider does not serve the partial record. The call-site anchor types `Page::builder()` as the
//! partial record and walks the step on it. The tree reaches `LabelFromName` through the partial
//! record's forwarding to `Page`, and names the builder in words at each hop. The block leads with
//! ``[CGP-E051] field `name` of `Page` is not set ``. None of the program's steps sets `name`, so
//! the block lacks a step help.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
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
impl<__Context__> Labeler<__Context__> for LabelFromName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn label(__context__: &__Context__) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("[{0}]", name))
        })
    }
}
impl<__Context__> IsProviderFor<LabelerComponent, __Context__, ()> for LabelFromName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `LabelFromName` for [`Labeler`].
pub struct LabelFromName;
pub struct Page {
    pub name: String,
    pub title: String,
}
impl HasField<Symbol!("name")> for Page {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Page {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl HasField<Symbol!("title")> for Page {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl HasFieldMut<Symbol!("title")> for Page {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &mut Self::Value {
        &mut self.title
    }
}
impl HasFields for Page {
    type Fields = Struct! { name: String, title: String };
}
impl HasFieldsRef for Page {
    type FieldsRef<'__a> = Struct! { name: &'__a String, title: &'__a String }
    where
        Self: '__a;
}
impl FromFields for Page {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            name: __field_0__.value,
            title: __field_1__.value,
        }
    }
}
impl ToFields for Page {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.name,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.title,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for Page {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.name,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.title,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`Page`].
pub struct __PartialPage<__F0__: MapType, __F1__: MapType> {
    pub name: <__F0__ as MapType>::Map<String>,
    pub title: <__F1__ as MapType>::Map<String>,
}
impl HasBuilder for Page {
    type Builder = __PartialPage<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialPage {
            name: (),
            title: (),
        }
    }
}
impl IntoBuilder for Page {
    type Builder = __PartialPage<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialPage {
            name: self.name,
            title: self.title,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialPage<__F0__, __F1__> {
    type Target = Page;
}
impl FinalizeBuild for __PartialPage<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Page {
            name: self.name,
            title: self.title,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("name"), __M2__> for __PartialPage<__M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPage<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.name,
            __PartialPage {
                name: __value__,
                title: self.title,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("title"), __M2__> for __PartialPage<__F0__, __M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPage<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("title")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.title,
            __PartialPage {
                name: self.name,
                title: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("name")> for __PartialPage<IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl<__F0__: MapType> HasField<Symbol!("title")> for __PartialPage<__F0__, IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialPage<__F0__, __F1__> {
    type Delegate = Page;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialPage<__F0__, __F1__>
where
    Page: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl DelegateComponent<LabelerComponent> for Page {
    type Delegate = LabelFromName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LabelerComponent, __Context__, __Params__> for Page
where
    LabelFromName: IsProviderFor<LabelerComponent, __Context__, __Params__>,
{}
///The trait for the `make_title` operation.
pub trait MakeTitle {
    ///The `make_title` operation.
    fn make_title(&self) -> String;
}
impl<__Context__> MakeTitle for __Context__
where
    Self: CanLabel,
{
    fn make_title(&self) -> String {
        self.label()
    }
}
///The builder step `build_title`, which inserts the value of `make_title`.
pub trait BuildTitle: IsFieldBuilderStep<Symbol!("title")> {
    ///The partial record after this step.
    type Output;
    ///Runs `make_title` and inserts its value into the record.
    fn build_title(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildTitle for __Context__
where
    __Context__: MakeTitle,
    __Context__: BuildField<Symbol!("title"), Value = String, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_title(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as MakeTitle>::make_title(&__context__);
        <__Context__ as BuildField<
            Symbol!("title"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _: Page = Page::builder()
        .build_title()
        .build_field(PhantomData::<Symbol!("name")>, "home".to_owned())
        .finalize_build();
}
