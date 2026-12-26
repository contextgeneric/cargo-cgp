#![feature(prelude_import)]
//! Builder steps that give a borrowed string, for an owned field and for a borrowed one.
//!
//! `build_title` gives a `&'a str`, and the field `title` is a `String`, so the step cannot set it.
//! The `help` offers the step all the same, since its type holds a lifetime of the step. The one
//! for `label` is right, since that field is a `&'a str` too.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Page<'a> {
    pub title: String,
    pub label: &'a str,
}
impl<'a> HasField<Symbol!("title")> for Page<'a> {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl<'a> HasFieldMut<Symbol!("title")> for Page<'a> {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &mut Self::Value {
        &mut self.title
    }
}
impl<'a> HasField<Symbol!("label")> for Page<'a> {
    type Value = &'a str;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &Self::Value {
        &self.label
    }
}
impl<'a> HasFieldMut<Symbol!("label")> for Page<'a> {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &mut Self::Value {
        &mut self.label
    }
}
impl<'a> HasFields for Page<'a> {
    type Fields = Struct! { title: String, label: &'a str };
}
impl<'a> HasFieldsRef for Page<'a> {
    type FieldsRef<'__a> = Struct! { title: &'__a String, label: &'__a &'a str }
    where
        Self: '__a;
}
impl<'a> FromFields for Page<'a> {
    fn from_fields(Cons(title, Cons(label, Nil)): Self::Fields) -> Self {
        Self {
            title: title.value,
            label: label.value,
        }
    }
}
impl<'a> ToFields for Page<'a> {
    fn to_fields(self) -> Self::Fields {
        Cons(
            ::core::convert::Into::into(self.title),
            Cons(::core::convert::Into::into(self.label), Nil),
        )
    }
}
impl<'a> ToFieldsRef for Page<'a> {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            ::core::convert::Into::into(&self.title),
            Cons(::core::convert::Into::into(&self.label), Nil),
        )
    }
}
///The partial builder for [`Page`].
pub struct __PartialPage<'a, __F0__: MapType, __F1__: MapType> {
    pub title: <__F0__ as MapType>::Map<String>,
    pub label: <__F1__ as MapType>::Map<&'a str>,
}
impl<'a> HasBuilder for Page<'a> {
    type Builder = __PartialPage<'a, IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialPage {
            title: (),
            label: (),
        }
    }
}
impl<'a> IntoBuilder for Page<'a> {
    type Builder = __PartialPage<'a, IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialPage {
            title: self.title,
            label: self.label,
        }
    }
}
impl<'a, __F0__: MapType, __F1__: MapType> PartialData
for __PartialPage<'a, __F0__, __F1__> {
    type Target = Page<'a>;
}
impl<'a> FinalizeBuild for __PartialPage<'a, IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Page {
            title: self.title,
            label: self.label,
        }
    }
}
impl<
    'a,
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("title"), __M2__> for __PartialPage<'a, __M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPage<'a, __M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("title")>,
        value: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.title,
            __PartialPage {
                title: value,
                label: self.label,
            },
        )
    }
}
impl<
    'a,
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("label"), __M2__> for __PartialPage<'a, __F0__, __M1__> {
    type Value = &'a str;
    type Mapper = __M1__;
    type Output = __PartialPage<'a, __F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("label")>,
        value: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.label,
            __PartialPage {
                title: self.title,
                label: value,
            },
        )
    }
}
impl<'a, __F1__: MapType> HasField<Symbol!("title")>
for __PartialPage<'a, IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl<'a, __F0__: MapType> HasField<Symbol!("label")>
for __PartialPage<'a, __F0__, IsPresent> {
    type Value = &'a str;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &Self::Value {
        &self.label
    }
}
impl<
    'a,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialPage<'a, __F0__, __F1__> {
    type Delegate = Page<'a>;
}
impl<
    'a,
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialPage<'a, __F0__, __F1__>
where
    Page<'a>: IsProviderFor<__Component__, __Context__, __Params__>,
{}
///The trait for the `default_title` operation.
pub trait DefaultTitle<'a> {
    ///The `default_title` operation.
    fn default_title(&self) -> &'a str;
}
impl<'a, __Context__> DefaultTitle<'a> for __Context__ {
    fn default_title(&self) -> &'a str {
        "Untitled"
    }
}
///The builder step `build_title`, which inserts the value of `default_title`.
pub trait BuildTitle<'a>: IsFieldBuilderStep<Symbol!("title")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_title` and inserts its value into the record.
    fn build_title(self) -> Self::Output;
}
impl<'a, __Context__, __Output__> BuildTitle<'a> for __Context__
where
    __Context__: DefaultTitle<'a>,
    __Context__: BuildField<Symbol!("title"), Value = &'a str, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_title(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultTitle<'a>>::default_title(&__context__);
        <__Context__ as BuildField<
            Symbol!("title"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `default_label` operation.
pub trait DefaultLabel<'a> {
    ///The `default_label` operation.
    fn default_label(&self) -> &'a str;
}
impl<'a, __Context__> DefaultLabel<'a> for __Context__ {
    fn default_label(&self) -> &'a str {
        "none"
    }
}
///The builder step `build_label`, which inserts the value of `default_label`.
pub trait BuildLabel<'a>: IsFieldBuilderStep<Symbol!("label")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_label` and inserts its value into the record.
    fn build_label(self) -> Self::Output;
}
impl<'a, __Context__, __Output__> BuildLabel<'a> for __Context__
where
    __Context__: DefaultLabel<'a>,
    __Context__: BuildField<Symbol!("label"), Value = &'a str, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_label(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultLabel<'a>>::default_label(&__context__);
        <__Context__ as BuildField<
            Symbol!("label"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _page: Page<'_> = Page::builder().finalize_build();
}
