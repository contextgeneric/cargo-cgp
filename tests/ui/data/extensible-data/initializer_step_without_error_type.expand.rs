#![feature(prelude_import)]
//! An initializer step whose function needs wiring that the context lacks.
//!
//! `#[builder(config => init_config)]` on a function without a receiver makes an initializer, which
//! runs on `App` itself. `parse_config` imports `HasErrorType.Error` and uses
//! `CanRaiseError<String>`, and `App` wires no error type. `App::init_config(" 4")` fails with
//! rustc's `E0599`, whose note names `App: ErrorTypeProvider<App>` as required by
//! `App: InitConfig`. The tool keeps rustc's output, and nothing names
//! `ErrorTypeProviderComponent`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::FinalizeBuild;
use cgp::prelude::*;
pub struct Config {
    pub size: u32,
}
pub struct App {
    pub config: Config,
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
impl HasFields for App {
    type Fields = Struct! { config: Config };
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Struct! { config: &'__a Config }
    where
        Self: '__a;
}
impl FromFields for App {
    fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
        Self { config: __field_0__.value }
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field {
                value: self.config,
                phantom: ::core::marker::PhantomData,
            },
            Nil,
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
            Nil,
        )
    }
}
///The partial builder for [`App`].
pub struct __PartialApp<__F0__: MapType> {
    pub config: <__F0__ as MapType>::Map<Config>,
}
impl HasBuilder for App {
    type Builder = __PartialApp<IsNothing>;
    fn builder() -> Self::Builder {
        __PartialApp { config: () }
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp<IsPresent>;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {
            config: self.config,
        }
    }
}
impl<__F0__: MapType> PartialData for __PartialApp<__F0__> {
    type Target = App;
}
impl FinalizeBuild for __PartialApp<IsPresent> {
    fn finalize_build(self) -> Self::Target {
        App { config: self.config }
    }
}
impl<__M1__: MapType, __M2__: MapType> UpdateField<Symbol!("config"), __M2__>
for __PartialApp<__M1__> {
    type Value = Config;
    type Mapper = __M1__;
    type Output = __PartialApp<__M2__>;
    fn update_field(
        self,
        _tag: ::core::marker::PhantomData<Symbol!("config")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (self.config, __PartialApp { config: __value__ })
    }
}
impl HasField<Symbol!("config")> for __PartialApp<IsPresent> {
    type Value = Config;
    fn get_field(
        &self,
        tag: ::core::marker::PhantomData<Symbol!("config")>,
    ) -> &Self::Value {
        &self.config
    }
}
impl<__F0__: MapType, __Component__> DelegateComponent<__Component__>
for __PartialApp<__F0__> {
    type Delegate = App;
}
impl<
    __F0__: MapType,
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialApp<__F0__>
where
    App: IsProviderFor<__Component__, __Context__, __Params__>,
{}
///The trait for the `parse_config` operation.
pub trait ParseConfig: HasErrorType {
    ///The `parse_config` operation.
    fn parse_config(text: &str) -> Result<Config, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseConfig for __Context__
where
    Self: CanRaiseError<String>,
    Self: HasErrorType,
{
    fn parse_config(text: &str) -> Result<Config, <Self as HasErrorType>::Error> {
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
///The builder step `init_config`, which inserts the value of `parse_config`.
pub trait InitConfig: IsFieldBuilderStep<Symbol!("config")> + HasErrorType {
    ///The partial record after this step.
    type Output;
    ///Runs `parse_config` and inserts its value into the record.
    fn init_config(
        __arg0__: &str,
    ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
}
impl<__Context__, __Output__> InitConfig for __Context__
where
    Self: HasErrorType,
    __Context__: ParseConfig + HasBuilder,
    <__Context__ as HasBuilder>::Builder: BuildField<
        Symbol!("config"),
        Value = Config,
        Output = __Output__,
    >,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn init_config(
        __arg0__: &str,
    ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
        let __value__ = <__Context__ as ParseConfig>::parse_config(__arg0__)?;
        let __context__ = <__Context__ as HasBuilder>::builder();
        ::core::result::Result::Ok(
            <<__Context__ as HasBuilder>::Builder as BuildField<
                Symbol!("config"),
            >>::build_field(__context__, ::core::marker::PhantomData, __value__),
        )
    }
}
fn main() {
    let _ = App::init_config(" 4").map(|builder| -> App { builder.finalize_build() });
}
