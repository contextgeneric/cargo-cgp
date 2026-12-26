#![feature(prelude_import)]
//! A builder step with needs of its own, called on the builder of a struct without fields.
//!
//! `build_report` sets a field that `App` does not declare. The function behind it audits through a
//! component that `App` does not wire, and reads a field that `App` lacks. The block has a cause
//! for each of the three. The one on the field that is read names the generated type
//! `__PartialApp`.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::HasBuilder;
use cgp::prelude::*;
pub trait CanAudit {
    fn audit(&self, message: &str);
}
impl<__Context__> CanAudit for __Context__
where
    __Context__: Auditor<__Context__>,
{
    fn audit(&self, message: &str) {
        __Context__::audit(self, message)
    }
}
///Provider trait for [`CanAudit`]. A provider imports this trait's component key, [`AuditorComponent`], beside it.
pub trait Auditor<__Context__>: IsProviderFor<AuditorComponent, __Context__, ()> {
    fn audit(__context__: &__Context__, message: &str);
}
impl<__Provider__, __Context__> Auditor<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AuditorComponent>
        + IsProviderFor<AuditorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AuditorComponent,
    >>::Delegate: Auditor<__Context__>,
{
    fn audit(__context__: &__Context__, message: &str) {
        <__Provider__ as DelegateComponent<
            AuditorComponent,
        >>::Delegate::audit(__context__, message)
    }
}
///Component marker for [`CanAudit`].
pub struct AuditorComponent;
impl<__Context__> Auditor<__Context__> for UseContext
where
    __Context__: CanAudit,
{
    fn audit(__context__: &__Context__, message: &str) {
        __Context__::audit(__context__, message)
    }
}
impl<__Context__> IsProviderFor<AuditorComponent, __Context__, ()> for UseContext
where
    __Context__: CanAudit,
{}
impl<__Context__, __Components__, __Path__> Auditor<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Auditor<__Context__>,
{
    fn audit(__context__: &__Context__, message: &str) {
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate::audit(__context__, message)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AuditorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AuditorComponent, __Context__, ()>
        + Auditor<__Context__>,
{}
pub struct App;
impl HasFields for App {
    type Fields = Nil;
}
impl HasFieldsRef for App {
    type FieldsRef<'__a> = Nil where Self: '__a;
}
impl FromFields for App {
    fn from_fields(Nil: Self::Fields) -> Self {
        Self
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
pub struct __PartialApp;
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
///The trait for the `write_report` operation.
pub trait WriteReport {
    ///The `write_report` operation.
    fn write_report(&self) -> String;
}
impl<__Context__> WriteReport for __Context__
where
    Self: CanAudit,
    Self: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{
    fn write_report(&self) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        );
        self.audit(name);
        name.to_owned()
    }
}
///The builder step `build_report`, which inserts the value of `write_report`.
pub trait BuildReport: IsFieldBuilderStep<Symbol!("report")> {
    ///The partial record after this step.
    type Output;
    ///Runs `write_report` and inserts its value into the record.
    fn build_report(self) -> Self::Output;
}
impl<__Context__, __Output__> BuildReport for __Context__
where
    __Context__: WriteReport,
    __Context__: BuildField<Symbol!("report"), Value = String, Output = __Output__>,
{
    ///The partial record after this step.
    type Output = __Output__;
    fn build_report(self) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as WriteReport>::write_report(&__context__);
        <__Context__ as BuildField<
            Symbol!("report"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
fn main() {
    let _ = App::builder().build_report();
}
