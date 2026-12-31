#![feature(prelude_import)]
//! Builder steps whose value holds a type that each call chooses, for a field of another shape.
//!
//! `build_body` gives a `Vec<T>` for a `Vec<u8>`, and `build_notes` any `T`, so these two can set
//! their fields, and the `help` names them. `build_title` gives a `Vec<T>` and `build_square` a
//! `(T, T)`. No `T` makes the first a `String` or the second a `(u8, u16)`, so no `help` offers
//! either.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub struct Page {
    pub title: String,
    pub body: Vec<u8>,
    pub notes: String,
    pub size: (u8, u16),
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
impl HasField<Symbol!("body")> for Page {
    type Value = Vec<u8>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("body")>,
    ) -> &Self::Value {
        &self.body
    }
}
impl HasFieldMut<Symbol!("body")> for Page {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("body")>,
    ) -> &mut Self::Value {
        &mut self.body
    }
}
impl HasField<Symbol!("notes")> for Page {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("notes")>,
    ) -> &Self::Value {
        &self.notes
    }
}
impl HasFieldMut<Symbol!("notes")> for Page {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("notes")>,
    ) -> &mut Self::Value {
        &mut self.notes
    }
}
impl HasField<Symbol!("size")> for Page {
    type Value = (u8, u16);
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("size")>,
    ) -> &Self::Value {
        &self.size
    }
}
impl HasFieldMut<Symbol!("size")> for Page {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("size")>,
    ) -> &mut Self::Value {
        &mut self.size
    }
}
impl HasFields for Page {
    type Fields = Struct! { title: String, body: Vec<u8>, notes: String, size: (u8, u16) };
}
impl HasFieldsRef for Page {
    type FieldsRef<'__a> = Struct! { title: &'__a String, body: &'__a Vec<u8>, notes: &'__a String, size: &'__a(u8, u16) }
    where
        Self: '__a;
}
impl FromFields for Page {
    fn from_fields(
        Cons(
            __field_0__,
            Cons(__field_1__, Cons(__field_2__, Cons(__field_3__, Nil))),
        ): Self::Fields,
    ) -> Self {
        Self {
            title: __field_0__.value,
            body: __field_1__.value,
            notes: __field_2__.value,
            size: __field_3__.value,
        }
    }
}
impl ToFields for Page {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.title,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.body,
                    phantom: ::core::marker::PhantomData,
                },
                Cons(
                    Field {
                        value: self.notes,
                        phantom: ::core::marker::PhantomData,
                    },
                    Cons(
                        Field {
                            value: self.size,
                            phantom: ::core::marker::PhantomData,
                        },
                        Nil,
                    ),
                ),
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
                value: &self.title,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.body,
                    phantom: ::core::marker::PhantomData,
                },
                Cons(
                    Field {
                        value: &self.notes,
                        phantom: ::core::marker::PhantomData,
                    },
                    Cons(
                        Field {
                            value: &self.size,
                            phantom: ::core::marker::PhantomData,
                        },
                        Nil,
                    ),
                ),
            ),
        )
    }
}
///The partial builder for [`Page`].
pub struct __PartialPage<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
> {
    pub title: <__F0__ as MapType>::Map<String>,
    pub body: <__F1__ as MapType>::Map<Vec<u8>>,
    pub notes: <__F2__ as MapType>::Map<String>,
    pub size: <__F3__ as MapType>::Map<(u8, u16)>,
}
impl HasBuilder for Page {
    type Builder = __PartialPage<IsNothing, IsNothing, IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialPage {
            title: (),
            body: (),
            notes: (),
            size: (),
        }
    }
}
impl IntoBuilder for Page {
    type Builder = __PartialPage<IsPresent, IsPresent, IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialPage {
            title: self.title,
            body: self.body,
            notes: self.notes,
            size: self.size,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType, __F2__: MapType, __F3__: MapType> PartialData
for __PartialPage<__F0__, __F1__, __F2__, __F3__> {
    type Target = Page;
}
impl FinalizeBuild for __PartialPage<IsPresent, IsPresent, IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Page {
            title: self.title,
            body: self.body,
            notes: self.notes,
            size: self.size,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
> UpdateField<Symbol!("title"), __M2__>
for __PartialPage<__M1__, __F1__, __F2__, __F3__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPage<__M2__, __F1__, __F2__, __F3__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("title")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.title,
            __PartialPage {
                title: __value__,
                body: self.body,
                notes: self.notes,
                size: self.size,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
    __F2__: MapType,
    __F3__: MapType,
> UpdateField<Symbol!("body"), __M2__>
for __PartialPage<__F0__, __M1__, __F2__, __F3__> {
    type Value = Vec<u8>;
    type Mapper = __M1__;
    type Output = __PartialPage<__F0__, __M2__, __F2__, __F3__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("body")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.body,
            __PartialPage {
                title: self.title,
                body: __value__,
                notes: self.notes,
                size: self.size,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __M1__: MapType,
    __M2__: MapType,
    __F3__: MapType,
> UpdateField<Symbol!("notes"), __M2__>
for __PartialPage<__F0__, __F1__, __M1__, __F3__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPage<__F0__, __F1__, __M2__, __F3__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("notes")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.notes,
            __PartialPage {
                title: self.title,
                body: self.body,
                notes: __value__,
                size: self.size,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("size"), __M2__>
for __PartialPage<__F0__, __F1__, __F2__, __M1__> {
    type Value = (u8, u16);
    type Mapper = __M1__;
    type Output = __PartialPage<__F0__, __F1__, __F2__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("size")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.size,
            __PartialPage {
                title: self.title,
                body: self.body,
                notes: self.notes,
                size: __value__,
            },
        )
    }
}
impl<__F1__: MapType, __F2__: MapType, __F3__: MapType> HasField<Symbol!("title")>
for __PartialPage<IsPresent, __F1__, __F2__, __F3__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl<__F0__: MapType, __F2__: MapType, __F3__: MapType> HasField<Symbol!("body")>
for __PartialPage<__F0__, IsPresent, __F2__, __F3__> {
    type Value = Vec<u8>;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("body")>,
    ) -> &Self::Value {
        &self.body
    }
}
impl<__F0__: MapType, __F1__: MapType, __F3__: MapType> HasField<Symbol!("notes")>
for __PartialPage<__F0__, __F1__, IsPresent, __F3__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("notes")>,
    ) -> &Self::Value {
        &self.notes
    }
}
impl<__F0__: MapType, __F1__: MapType, __F2__: MapType> HasField<Symbol!("size")>
for __PartialPage<__F0__, __F1__, __F2__, IsPresent> {
    type Value = (u8, u16);
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("size")>,
    ) -> &Self::Value {
        &self.size
    }
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __Component__,
> DelegateComponent<__Component__> for __PartialPage<__F0__, __F1__, __F2__, __F3__> {
    type Delegate = Page;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __F2__: MapType,
    __F3__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialPage<__F0__, __F1__, __F2__, __F3__>
where
    Page: IsProviderFor<__Component__, __Context__, __Params__>,
{}
///The trait for the `no_items` operation.
pub trait NoItems<T> {
    ///The `no_items` operation.
    fn no_items(&self) -> Vec<T>;
}
impl<__Context__, T> NoItems<T> for __Context__ {
    fn no_items(&self) -> Vec<T> {
        Vec::new()
    }
}
///The builder step `build_title`, which inserts the value of `no_items`.
pub trait BuildTitle<T>: IsFieldBuilderStep<Symbol!("title")> {
    ///The partial record after this step.
    type Output;
    ///Runs `no_items` and inserts its value into the record.
    fn build_title(self) -> Self::Output;
}
impl<__Context__, T, __Output__> BuildTitle<T> for __Context__
where
    __Context__: NoItems<T>,
    __Context__: BuildField<Symbol!("title"), Value = Vec<T>, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_title(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as NoItems<T>>::no_items(&__context__);
        <__Context__ as BuildField<
            Symbol!("title"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `no_bytes` operation.
pub trait NoBytes<T> {
    ///The `no_bytes` operation.
    fn no_bytes(&self) -> Vec<T>;
}
impl<__Context__, T> NoBytes<T> for __Context__ {
    fn no_bytes(&self) -> Vec<T> {
        Vec::new()
    }
}
///The builder step `build_body`, which inserts the value of `no_bytes`.
pub trait BuildBody<T>: IsFieldBuilderStep<Symbol!("body")> {
    ///The partial record after this step.
    type Output;
    ///Runs `no_bytes` and inserts its value into the record.
    fn build_body(self) -> Self::Output;
}
impl<__Context__, T, __Output__> BuildBody<T> for __Context__
where
    __Context__: NoBytes<T>,
    __Context__: BuildField<Symbol!("body"), Value = Vec<T>, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_body(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as NoBytes<T>>::no_bytes(&__context__);
        <__Context__ as BuildField<
            Symbol!("body"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `default_notes` operation.
pub trait DefaultNotes<T: Default> {
    ///The `default_notes` operation.
    fn default_notes(&self) -> T;
}
impl<__Context__, T: Default> DefaultNotes<T> for __Context__ {
    fn default_notes(&self) -> T {
        T::default()
    }
}
///The builder step `build_notes`, which inserts the value of `default_notes`.
pub trait BuildNotes<T: Default>: IsFieldBuilderStep<Symbol!("notes")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_notes` and inserts its value into the record.
    fn build_notes(self) -> Self::Output;
}
impl<__Context__, T: Default, __Output__> BuildNotes<T> for __Context__
where
    __Context__: DefaultNotes<T>,
    __Context__: BuildField<Symbol!("notes"), Value = T, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_notes(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultNotes<T>>::default_notes(&__context__);
        <__Context__ as BuildField<
            Symbol!("notes"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `square` operation.
pub trait Square<T: Default> {
    ///The `square` operation.
    fn square(&self) -> (T, T);
}
impl<__Context__, T: Default> Square<T> for __Context__ {
    fn square(&self) -> (T, T) {
        (T::default(), T::default())
    }
}
///The builder step `build_square`, which inserts the value of `square`.
pub trait BuildSquare<T: Default>: IsFieldBuilderStep<Symbol!("size")> {
    ///The partial record after this step.
    type Output;
    ///Runs `square` and inserts its value into the record.
    fn build_square(self) -> Self::Output;
}
impl<__Context__, T: Default, __Output__> BuildSquare<T> for __Context__
where
    __Context__: Square<T>,
    __Context__: BuildField<Symbol!("size"), Value = (T, T), Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_square(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as Square<T>>::square(&__context__);
        <__Context__ as BuildField<
            Symbol!("size"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _page: Page = Page::builder().finalize_build();
}
