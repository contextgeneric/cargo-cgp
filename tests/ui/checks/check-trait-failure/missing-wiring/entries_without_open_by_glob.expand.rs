#![feature(prelude_import)]
//! Entries without `open`, for a component and an abstract type that a glob import brings in.
//!
//! `App` wires `@GraderComponent.Essay` and `@MarkTypeProviderComponent.Essay`. Both keys come from
//! another crate, whose module `grades` is imported with a glob. The components reach the entries
//! only through the redirect that `open` adds, so no lookup reaches them. After a glob import, the
//! compiler prints each key with its path, so the printed key differs from the component's name.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::grades::*;
pub struct Essay;
impl<__Context__> Grader<__Context__, Essay> for GradeByLength {
    fn grade(__context__: &__Context__, _item: &Essay) -> u8 {
        0
    }
}
impl<__Context__> IsProviderFor<GraderComponent, __Context__, (Essay)>
for GradeByLength {}
///Provider `GradeByLength` for [`Grader`].
pub struct GradeByLength;
pub struct App;
impl<
    __Wildcard__,
> DelegateComponent<PathCons<GraderComponent, PathCons<Essay, __Wildcard__>>> for App {
    type Delegate = GradeByLength;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<GraderComponent, PathCons<Essay, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    GradeByLength: IsProviderFor<
        PathCons<GraderComponent, PathCons<Essay, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<MarkTypeProviderComponent, PathCons<Essay, __Wildcard__>>>
for App {
    type Delegate = UseType<u8>;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<MarkTypeProviderComponent, PathCons<Essay, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseType<
        u8,
    >: IsProviderFor<
        PathCons<MarkTypeProviderComponent, PathCons<Essay, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GraderComponent, Essay> for App {}
impl __CheckApp<MarkTypeProviderComponent, Essay> for App {}
fn main() {}
