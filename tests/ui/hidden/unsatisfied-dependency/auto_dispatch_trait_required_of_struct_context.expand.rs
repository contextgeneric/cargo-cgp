#![feature(prelude_import)]
//! A provider that requires a `#[cgp_auto_dispatch]` trait of a struct context.
//!
//! `ReportArea` uses `HasArea`, and the struct `App` does not implement it. The trait's only impl
//! is its blanket impl for enums, which `App` can never use. The tool ends the chain at
//! ``[CGP-E117] the trait bound `App: HasArea` is not satisfied``, below the check's consumer and
//! the provider, and does not blame `App`'s missing `HasFields` or `HasExtractorRef`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasArea {
    fn area(&self) -> f64;
}
#[doc(hidden)]
#[allow(non_camel_case_types)]
pub trait __CgpDispatchWalk__HasArea__area<'__a__, __Extractor__> {
    fn dispatch(__arg_0__: __Extractor__) -> f64;
}
impl<
    '__a__,
    __Extractor__,
    __Tag__,
    __Value__,
    __Rest__,
> __CgpDispatchWalk__HasArea__area<'__a__, __Extractor__>
for Either<Field<__Tag__, __Value__>, __Rest__>
where
    __Value__: '__a__,
    __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
    __Value__: HasArea,
    __Rest__: __CgpDispatchWalk__HasArea__area<
        '__a__,
        <__Extractor__ as ExtractField<__Tag__>>::Remainder,
    >,
{
    fn dispatch(__arg_0__: __Extractor__) -> f64 {
        match ExtractField::extract_field(
            __arg_0__,
            ::core::marker::PhantomData::<__Tag__>,
        ) {
            ::core::result::Result::Ok(__value__) => {
                <__Value__ as HasArea>::area(__value__)
            }
            ::core::result::Result::Err(__remainder__) => {
                <__Rest__ as __CgpDispatchWalk__HasArea__area<
                    '__a__,
                    <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                >>::dispatch(__remainder__)
            }
        }
    }
}
impl<'__a__, __Extractor__> __CgpDispatchWalk__HasArea__area<'__a__, __Extractor__>
for Void
where
    __Extractor__: FinalizeExtract,
{
    fn dispatch(__arg_0__: __Extractor__) -> f64 {
        FinalizeExtract::finalize_extract(__arg_0__)
    }
}
impl<__Variants__> HasArea for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasArea__area<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn area(&self) -> f64 {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasArea__area<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
}
pub trait CanReportArea {
    fn report_area(&self) -> String;
}
impl<__Context__> CanReportArea for __Context__
where
    __Context__: AreaReporter<__Context__>,
{
    fn report_area(&self) -> String {
        <__Context__ as AreaReporter<__Context__>>::report_area(self)
    }
}
///Provider trait for [`CanReportArea`]. A provider imports this trait's component key, [`AreaReporterComponent`], beside it.
pub trait AreaReporter<
    __Context__,
>: IsProviderFor<AreaReporterComponent, __Context__, ()> {
    fn report_area(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> AreaReporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AreaReporterComponent>
        + IsProviderFor<AreaReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AreaReporterComponent,
    >>::Delegate: AreaReporter<__Context__>,
{
    fn report_area(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            AreaReporterComponent,
        >>::Delegate as AreaReporter<__Context__>>::report_area(__context__)
    }
}
///Component marker for [`CanReportArea`].
pub struct AreaReporterComponent;
impl<__Context__> AreaReporter<__Context__> for UseContext
where
    __Context__: CanReportArea,
{
    fn report_area(__context__: &__Context__) -> String {
        <__Context__ as CanReportArea>::report_area(__context__)
    }
}
impl<__Context__> IsProviderFor<AreaReporterComponent, __Context__, ()> for UseContext
where
    __Context__: CanReportArea,
{}
impl<__Context__, __Components__, __Path__> AreaReporter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: AreaReporter<__Context__>,
{
    fn report_area(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AreaReporter<__Context__>>::report_area(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AreaReporterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AreaReporterComponent, __Context__, ()>
        + AreaReporter<__Context__>,
{}
impl<__Context__> AreaReporter<__Context__> for ReportArea
where
    __Context__: HasArea,
{
    fn report_area(__context__: &__Context__) -> String {
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("{0}", __context__.area()))
        })
    }
}
impl<__Context__> IsProviderFor<AreaReporterComponent, __Context__, ()> for ReportArea
where
    __Context__: HasArea,
{}
///Provider `ReportArea` for [`AreaReporter`].
pub struct ReportArea;
pub struct App;
impl DelegateComponent<AreaReporterComponent> for App {
    type Delegate = ReportArea;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaReporterComponent, __Context__, __Params__> for App
where
    ReportArea: IsProviderFor<AreaReporterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<AreaReporterComponent, ()> for App {}
fn main() {}
