#![feature(prelude_import)]
//! A builder step called on the builder of a struct that has no fields.
//!
//! `build_config` sets the field `config`, which `App` does not declare. The tool knows a builder
//! by its marker parameters, and the builder of a struct without fields has none. So the block
//! names the generated type `__PartialApp` and its unmet `UpdateField` bound. For a struct with
//! another field, it reads ``missing field `config` on `App` `` instead.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;
pub struct App {}
impl HasFields for App {
    type Fields = Nil;
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Nil where Self: '__a;
}
impl FromFields for App {
    fn from_fields(Nil: Self::Fields) -> Self {
        Self {}
    }
}
impl ToFields for App {
    fn to_fields(self) -> Self::Fields {
        Nil
    }
}
impl ToFieldsRef for App {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Nil
    }
}
///The partial builder for [`App`].
pub struct __PartialApp {}
impl HasBuilder for App {
    type Builder = __PartialApp;
    fn builder() -> Self::Builder {
        __PartialApp {}
    }
}
impl IntoBuilder for App {
    type Builder = __PartialApp;
    fn into_builder(self) -> Self::Builder {
        __PartialApp {}
    }
}
impl PartialData for __PartialApp {
    type Target = App;
}
impl FinalizeBuild for __PartialApp {
    fn finalize_build(self) -> Self::Target {
        App {}
    }
}
impl<__Component__> DelegateComponent<__Component__> for __PartialApp {
    type Delegate = App;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialApp
where
    App: IsProviderFor<__Component__, __Context__, __Params__>,
{}
///The trait for the `default_config` operation.
pub trait DefaultConfig {
    ///The `default_config` operation.
    fn default_config(&self) -> u8;
}
impl<__Context__> DefaultConfig for __Context__ {
    fn default_config(&self) -> u8 {
        1
    }
}
///The builder step `build_config`, which inserts the value of `default_config`.
pub trait BuildConfig: IsFieldBuilderStep<Symbol!("config")> {
    ///The partial record after this step.
    type Output;
    ///Runs `default_config` and inserts its value into the record.
    fn build_config(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildConfig for __Context__
where
    __Context__: DefaultConfig,
    __Context__: BuildField<Symbol!("config"), Value = u8, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_config(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as DefaultConfig>::default_config(&__context__);
        <__Context__ as BuildField<
            Symbol!("config"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _ = App::builder().build_config();
}
