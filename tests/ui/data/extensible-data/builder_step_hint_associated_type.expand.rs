#![feature(prelude_import)]
//! Builder steps whose value and field name one type in two ways.
//!
//! `Ascii::Text` stands for `String`. `build_title` gives the associated type for a `String` field,
//! and `build_body` a `String` for a field of the associated type. Both steps set their fields, so
//! each has its `help`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
pub trait Encoding {
    type Text;
}
pub struct Ascii;
impl Encoding for Ascii {
    type Text = String;
}
pub struct Page {
    pub title: String,
    pub body: <Ascii as Encoding>::Text,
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
    type Value = <Ascii as Encoding>::Text;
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
impl HasFields for Page {
    type Fields = Struct! { title: String, body:<Ascii as Encoding>::Text };
}
impl HasFieldsRef for Page {
    type FieldsRef<'__a> = Struct! { title: &'__a String, body: &'__a<Ascii as Encoding>::Text }
    where
        Self: '__a;
}
impl FromFields for Page {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            title: __field_0__.value,
            body: __field_1__.value,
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
                value: &self.title,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.body,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`Page`].
pub struct __PartialPage<__F0__: MapType, __F1__: MapType> {
    pub title: <__F0__ as MapType>::Map<String>,
    pub body: <__F1__ as MapType>::Map<<Ascii as Encoding>::Text>,
}
impl HasBuilder for Page {
    type Builder = __PartialPage<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialPage {
            title: (),
            body: (),
        }
    }
}
impl IntoBuilder for Page {
    type Builder = __PartialPage<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialPage {
            title: self.title,
            body: self.body,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialPage<__F0__, __F1__> {
    type Target = Page;
}
impl FinalizeBuild for __PartialPage<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Page {
            title: self.title,
            body: self.body,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("title"), __M2__> for __PartialPage<__M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPage<__M2__, __F1__>;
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
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("body"), __M2__> for __PartialPage<__F0__, __M1__> {
    type Value = <Ascii as Encoding>::Text;
    type Mapper = __M1__;
    type Output = __PartialPage<__F0__, __M2__>;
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
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("title")> for __PartialPage<IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl<__F0__: MapType> HasField<Symbol!("body")> for __PartialPage<__F0__, IsPresent> {
    type Value = <Ascii as Encoding>::Text;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("body")>,
    ) -> &Self::Value {
        &self.body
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
///The trait for the `default_title` operation.
pub trait DefaultTitle {
    ///The `default_title` operation.
    fn default_title(&self) -> <Ascii as Encoding>::Text;
}
impl<__Context__> DefaultTitle for __Context__ {
    fn default_title(&self) -> <Ascii as Encoding>::Text {
        "Untitled".to_owned()
    }
}
///The builder step `build_title`, which inserts the value of `default_title`.
pub trait BuildTitle: IsFieldBuilderStep<Symbol!("title")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_title` and inserts its value into the record.
    fn build_title(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildTitle for __Context__
where
    __Context__: DefaultTitle,
    __Context__: BuildField<
        Symbol!("title"),
        Value = <Ascii as Encoding>::Text,
        Output = __Output__,
    >,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_title(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultTitle>::default_title(&__context__);
        <__Context__ as BuildField<
            Symbol!("title"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
///The trait for the `default_body` operation.
pub trait DefaultBody {
    ///The `default_body` operation.
    fn default_body(&self) -> String;
}
impl<__Context__> DefaultBody for __Context__ {
    fn default_body(&self) -> String {
        String::new()
    }
}
///The builder step `build_body`, which inserts the value of `default_body`.
pub trait BuildBody: IsFieldBuilderStep<Symbol!("body")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_body` and inserts its value into the record.
    fn build_body(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildBody for __Context__
where
    __Context__: DefaultBody,
    __Context__: BuildField<Symbol!("body"), Value = String, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_body(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultBody>::default_body(&__context__);
        <__Context__ as BuildField<
            Symbol!("body"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _page: Page = Page::builder().finalize_build();
}
