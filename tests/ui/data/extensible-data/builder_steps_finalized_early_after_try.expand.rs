#![feature(prelude_import)]
//! A chain of builder steps that applies `?` to a fallible step and finalizes before every field is
//! built.
//!
//! `build_config` runs `parse_config`, which returns a `Result`, so the chain writes
//! `App::builder().build_config(text)?`. The chain never builds `database`, so the partial record
//! lacks a `finalize_build` method. The data-call anchor types the receiver of `finalize_build`
//! through the `?`, as the `Ok` type of `build_config`'s output, the builder with `config` set. The
//! block leads with ``[CGP-E050] field `database` of `App` is not set ``.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;
pub struct Config {
    pub size: u32,
}
pub struct Database;
pub struct App {
    pub config: Config,
    pub database: Database,
}
impl HasField<Symbol!("config")> for App {
    type Value = Config;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl HasFieldMut<Symbol!("config")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &mut Self::Value {
        &mut self.config
    }
}
impl HasField<Symbol!("database")> for App {
    type Value = Database;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
    }
}
impl HasFieldMut<Symbol!("database")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &mut Self::Value {
        &mut self.database
    }
}
impl HasFields for App {
    type Fields = Struct! { config: Config, database: Database };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config, database: &'__a Database }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            config: __field_0__.value,
            database: __field_1__.value,
        }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.config,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: self.database,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
impl ToFieldsRef for App {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field {
                value: &self.config,
                phantom: ::core::marker::PhantomData,
            },
            Cons(
                Field {
                    value: &self.database,
                    phantom: ::core::marker::PhantomData,
                },
                Nil,
            ),
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType, __F1__: MapType> {
    pub config: <__F0__ as MapType>::Map<Config>,
    pub database: <__F1__ as MapType>::Map<Database>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing, IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp {
            config: (),
            database: (),
        }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent, IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
            database: self.database,
        }
    }
}
impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialApp<__F0__, __F1__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App {
            config: self.config,
            database: self.database,
        }
    }
}
impl<
    __M1__: MapType,
    __M2__: MapType,
    __F1__: MapType,
> UpdateField<Symbol!("config"), __M2__> for __PartialApp<__M1__, __F1__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__, __F1__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("config")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.config,
            __PartialApp {
                config: __value__,
                database: self.database,
            },
        )
    }
}
impl<
    __F0__: MapType,
    __M1__: MapType,
    __M2__: MapType,
> UpdateField<Symbol!("database"), __M2__> for __PartialApp<__F0__, __M1__> {
    type Value = Database;
    type Mapper = __M1__;
    type Output = __PartialApp<__F0__, __M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("database")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.database,
            __PartialApp {
                config: self.config,
                database: __value__,
            },
        )
    }
}
impl<__F1__: MapType> HasField<Symbol!("config")> for __PartialApp<IsPresent, __F1__> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl<__F0__: MapType> HasField<Symbol!("database")> for __PartialApp<__F0__, IsPresent> {
    type Value = Database;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("database")>,
    ) -> &Self::Value {
        &self.database
    }
}
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialApp<__F0__, __F1__> {
    type Delegate = App;
}
impl<
    __F0__: MapType,
    __F1__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialApp<__F0__, __F1__>
where
    App: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorRaiserComponent> for App {
    type Delegate = RaiseFrom;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RaiseFrom: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
///The trait for the `parse_config` operation.
pub trait ParseConfig: HasErrorType {
    ///The `parse_config` operation.
    fn parse_config(&self, text: &str) -> Result<Config, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseConfig for __Context__
where
    Self: CanRaiseError<String>,
    Self: HasErrorType,
{
    fn parse_config(&self, text: &str) -> Result<Config, <Self as HasErrorType>::Error> {
        let size = text
            .trim()
            .parse()
            .map_err(|_| Self::raise_error(
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("bad size in {0:?}", text))
                }),
            ))?;
        Ok(Config { size })
    }
}
///The builder step `build_config`, which inserts the value of `parse_config`.
pub trait BuildConfig: IsFieldBuilderStep<Symbol!("config")> + HasErrorType {
    ///The partial record after this step.
    type Output;
    ///Runs `parse_config` and inserts its value into the record.
    fn build_config(
        self,
        __arg0__: &str,
    ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
}
impl<__Context__, __Output__> BuildConfig for __Context__
where
    Self: HasErrorType,
    __Context__: ParseConfig,
    __Context__: BuildField<Symbol!("config"), Value = Config, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_config(
        self,
        __arg0__: &str,
    ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
        let __context__ = self;
        let __value__ = <__Context__ as ParseConfig>::parse_config(
            &__context__,
            __arg0__,
        )?;
        ::core::result::Result::Ok(
            <__Context__ as BuildField<
                Symbol!("config"),
            >>::build_field(__context__, ::core::marker::PhantomData, __value__),
        )
    }
}
fn load(text: &str) -> Result<App, String> {
    let app = App::builder().build_config(text)?.finalize_build();
    Ok(app)
}
fn main() {
    let _ = load("3");
}
