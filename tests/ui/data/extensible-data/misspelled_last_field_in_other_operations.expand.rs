#![feature(prelude_import)]
//! A tag that names no field of a struct with one field, in several operations on its builder.
//!
//! In each call only one impl applies, so rustc reports an `E0308`: on the tag for `take_field`,
//! for `set` on an optional builder, for a tag that a variable holds, for an index past the only
//! field of a tuple struct, and for a name that is close to none. Each reads as the missing field,
//! with a `help` where a similar one exists. Where the value has another type too, the `E0308` is
//! on the method's name. It names the missing field alone, since the type that the value needs
//! depends on the field.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{BuildField, HasBuilder, TakeField};
use cgp::core::field::types::Index;
use cgp::extra::field::impls::{SetOptional, ToOptional};
use cgp::prelude::*;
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
impl HasFields for Person {
    type Fields = Struct! { name: String };
}
impl HasFieldsRef for Person {
    type FieldsRef<'__a> = Struct! { name: &'__a String }
    where
        Self: '__a;
}
impl FromFields for Person {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { name: __field_0__.value }
    }
}
impl ToFields for Person {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.name,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
impl ToFieldsRef for Person {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.name,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`Person`].
pub struct __PartialPerson<__F0__: MapType> {
    pub name: <__F0__ as MapType>::Map<String>,
}
impl HasBuilder for Person {
    type Builder = __PartialPerson<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialPerson { name: () }
    }
}
impl IntoBuilder for Person {
    type Builder = __PartialPerson<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialPerson { name: self.name }
    }
}
impl<__F0__: MapType> PartialData for __PartialPerson<__F0__> {
    type Target = Person;
}
impl FinalizeBuild for __PartialPerson<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Person { name: self.name }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("name"), __M2__>
for __PartialPerson<__M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPerson<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.name, __PartialPerson { name: __value__ })
    }
}
impl HasField<Symbol!("name")> for __PartialPerson<IsPresent> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialPerson<__F0__> {
    type Delegate = Person;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialPerson<__F0__>
where
    Person: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Label(pub String);
impl HasField<Index<0>> for Label {
    type Value = String;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
        &self.0
    }
}
impl HasFieldMut<Index<0>> for Label {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<0>>,
    ) -> &mut Self::Value {
        &mut self.0
    }
}
impl HasFields for Label {
    type Fields = Struct!(String);
}
impl HasFieldsRef for Label {
    type FieldsRef<'__a> = Struct!(&'__a String) where Self: '__a;
}
impl FromFields for Label {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self(__field_0__.value)
    }
}
impl ToFields for Label {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.0,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
impl ToFieldsRef for Label {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.0,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
        )
    }
}
///The partial builder for [`Label`].
pub struct __PartialLabel<__F0__: MapType>(pub <__F0__ as MapType>::Map<String>);
impl HasBuilder for Label {
    type Builder = __PartialLabel<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialLabel { 0: () }
    }
}
impl IntoBuilder for Label {
    type Builder = __PartialLabel<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialLabel { 0: self.0 }
    }
}
impl<__F0__: MapType> PartialData for __PartialLabel<__F0__> {
    type Target = Label;
}
impl FinalizeBuild for __PartialLabel<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Label { 0: self.0 }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Index<0>, __M2__>
for __PartialLabel<__M1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialLabel<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Index<0>>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.0, __PartialLabel { 0: __value__ })
    }
}
impl HasField<Index<0>> for __PartialLabel<IsPresent> {
    type Value = String;
    fn get_field(&self, tag: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
        &self.0
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialLabel<__F0__> {
    type Delegate = Label;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialLabel<__F0__>
where
    Label: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {
    let person = Person::builder()
        .build_field(PhantomData::<Symbol!("name")>, "Alice".to_owned());
    let _ = person.take_field(PhantomData::<Symbol!("nmae")>);
    let _ = Person::builder()
        .to_optional()
        .set(PhantomData::<Symbol!("naem")>, "Alice".to_owned());
    let tag = PhantomData::<Symbol!("nane")>;
    let _ = Person::builder().build_field(tag, "Alice".to_owned());
    let _ = Label::builder().build_field(PhantomData::<Index<1>>, "Alice".to_owned());
    let _ = Person::builder()
        .build_field(PhantomData::<Symbol!("address")>, "Alice".to_owned());
    let _ = Person::builder().build_field(PhantomData::<Symbol!("nam")>, 5_u8);
}
