#![feature(prelude_import)]
//! A record merged into a builder whose field of the same name has another type.
//!
//! `Half` holds `name` as a `u8`, and `Person` needs a `String`. The headline states both types,
//! but names the generated type of the builder and the associated type of an operation inside
//! `build_from`. It never says that the field is `name`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;
pub struct Person {
    pub name: String,
    pub age: u8,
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
impl HasField<Symbol!("age")> for Person {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &Self::Value {
        &self.age
    }
}
impl HasFieldMut<Symbol!("age")> for Person {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &mut Self::Value {
        &mut self.age
    }
}
impl HasFields for Person {
    type Fields = Struct! { name: String, age: u8 };
}
impl HasFieldsRef for Person {
    type FieldsRef<'__a> = Struct! { name: &'__a String, age: &'__a u8 }
    where
        Self: '__a;
}
impl FromFields for Person {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            name: __field_0__.value,
            age: __field_1__.value,
        }
    }
}
impl ToFields for Person {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.name,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.age,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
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
            Cons(
                Field {
                    value: &self.age,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`Person`].
pub struct __PartialPerson<__F0__: MapType, __F1__: MapType> {
    pub name: <__F0__ as MapType>::Map<String>,
    pub age: <__F1__ as MapType>::Map<u8>,
}
impl HasBuilder for Person {
    type Builder = __PartialPerson<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialPerson {
            name: (),
            age: (),
        }
    }
}
impl IntoBuilder for Person {
    type Builder = __PartialPerson<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialPerson {
            name: self.name,
            age: self.age,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialPerson<__F0__, __F1__> {
    type Target = Person;
}
impl FinalizeBuild for __PartialPerson<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Person {
            name: self.name,
            age: self.age,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("name"), __M2__> for __PartialPerson<__M1__, __F1__> {
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPerson<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.name,
            __PartialPerson {
                name: __value__,
                age: self.age,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("age"), __M2__> for __PartialPerson<__F0__, __M1__> {
    type Value = u8;
    type Mapper = __M1__;
    type Output = __PartialPerson<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("age")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.age,
            __PartialPerson {
                name: self.name,
                age: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("name")> for __PartialPerson<IsPresent, __F1__> {
    type Value = String;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl<__F0__: MapType> HasField<Symbol!("age")> for __PartialPerson<__F0__, IsPresent> {
    type Value = u8;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &Self::Value {
        &self.age
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialPerson<__F0__, __F1__> {
    type Delegate = Person;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__>
for __PartialPerson<__F0__, __F1__>
where
    Person: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub struct Half {
    pub name: u8,
}
impl HasField<Symbol!("name")> for Half {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Half {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl HasFields for Half {
    type Fields = Struct! { name: u8 };
}
impl HasFieldsRef for Half {
    type FieldsRef<'__a> = Struct! { name: &'__a u8 }
    where
        Self: '__a;
}
impl FromFields for Half {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { name: __field_0__.value }
    }
}
impl ToFields for Half {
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
impl ToFieldsRef for Half {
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
///The partial builder for [`Half`].
pub struct __PartialHalf<__F0__: MapType> {
    pub name: <__F0__ as MapType>::Map<u8>,
}
impl HasBuilder for Half {
    type Builder = __PartialHalf<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialHalf { name: () }
    }
}
impl IntoBuilder for Half {
    type Builder = __PartialHalf<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialHalf { name: self.name }
    }
}
impl<__F0__: MapType> PartialData for __PartialHalf<__F0__> {
    type Target = Half;
}
impl FinalizeBuild for __PartialHalf<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Half { name: self.name }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("name"), __M2__>
for __PartialHalf<__M1__> {
    type Value = u8;
    type Mapper = __M1__;
    type Output = __PartialHalf<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.name, __PartialHalf { name: __value__ })
    }
}
impl HasField<Symbol!("name")> for __PartialHalf<IsPresent> {
    type Value = u8;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialHalf<__F0__> {
    type Delegate = Half;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialHalf<__F0__>
where
    Half: IsProviderFor<__Component__, __Context__, __Params__>,
{}
fn main() {
    let _ = Person::builder().build_from(Half { name: 1 });
}
