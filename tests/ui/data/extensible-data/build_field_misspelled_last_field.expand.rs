#![feature(prelude_import)]
//! A field tag misspelled on the builder of a struct with one field.
//!
//! With only the `name` impl to choose from, rustc settles on it and reports the tag argument as an
//! `E0308`, whose text names neither field. The tool's note shows both names, and the rest of the
//! error is as rustc wrote it. The cause that the data-call anchor finds, the missing field `nmae`,
//! is no state of the builder, so the tool does not take it as what the mismatch means.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{BuildField, HasBuilder};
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
    fn from_fields(Cons(name, Nil): Self::Fields) -> Self {
        Self { name: name.value }
    }
}
impl ToFields for Person {
    fn to_fields(self) -> Self::Fields {
        Cons(::core::convert::Into::into(self.name), Nil)
    }
}
impl ToFieldsRef for Person {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(::core::convert::Into::into(&self.name), Nil)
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
        value: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.name, __PartialPerson { name: value })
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
fn main() {
    let _ = Person::builder()
        .build_field(PhantomData::<Symbol!("nmae")>, "Alice".to_owned());
}
