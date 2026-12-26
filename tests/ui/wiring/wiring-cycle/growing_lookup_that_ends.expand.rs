#![feature(prelude_import)]
//! A long lookup that grows at every step, and ends.
//!
//! `WorkStep` takes one item off a list of sixty, and puts more than that into the state beside it.
//! So each requirement is larger than the last, and the compiler gives up on the first ones. The
//! lookup still ends, once the list is empty. The tool sees that no requirement holds an earlier
//! one, since the list gets shorter, and keeps rustc's error, whose advice to raise the recursion
//! limit is right here.
//!
//! The tool also prints a warning that rustc does not give for this program. Its own questions to
//! the solver, on the steps of the lookup, go past the recursion limit.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;
pub trait CanWork<Job> {
    fn work(&self, job: Job);
}
impl<__Context__, Job> CanWork<Job> for __Context__
where
    __Context__: Worker<__Context__, Job>,
{
    fn work(&self, job: Job) {
        __Context__::work(self, job)
    }
}
///Provider trait for [`CanWork`]. A provider imports this trait's component key, [`WorkerComponent`], beside it.
pub trait Worker<__Context__, Job>: IsProviderFor<WorkerComponent, __Context__, (Job)> {
    fn work(__context__: &__Context__, job: Job);
}
impl<__Provider__, __Context__, Job> Worker<__Context__, Job> for __Provider__
where
    __Provider__: DelegateComponent<WorkerComponent>
        + IsProviderFor<WorkerComponent, __Context__, (Job)>,
    <__Provider__ as DelegateComponent<
        WorkerComponent,
    >>::Delegate: Worker<__Context__, Job>,
{
    fn work(__context__: &__Context__, job: Job) {
        <__Provider__ as DelegateComponent<
            WorkerComponent,
        >>::Delegate::work(__context__, job)
    }
}
///Component marker for [`CanWork`].
pub struct WorkerComponent;
impl<__Context__, Job> Worker<__Context__, Job> for UseContext
where
    __Context__: CanWork<Job>,
{
    fn work(__context__: &__Context__, job: Job) {
        __Context__::work(__context__, job)
    }
}
impl<__Context__, Job> IsProviderFor<WorkerComponent, __Context__, (Job)> for UseContext
where
    __Context__: CanWork<Job>,
{}
impl<__Context__, Job, __Components__, __Path__> Worker<__Context__, Job>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Job)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Job)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Job)>>::Output,
    >>::Delegate: Worker<__Context__, Job>,
{
    fn work(__context__: &__Context__, job: Job) {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Job)>>::Output,
        >>::Delegate::work(__context__, job)
    }
}
impl<
    __Context__,
    Job,
    __Components__,
    __Path__,
> IsProviderFor<WorkerComponent, __Context__, (Job)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Job)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Job)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Job)>>::Output,
    >>::Delegate: IsProviderFor<WorkerComponent, __Context__, (Job)>
        + Worker<__Context__, Job>,
{}
pub struct State<Items, Done>(pub Items, pub Done);
pub trait HasItems {
    type Items;
}
pub struct Long;
impl HasItems for Long {
    type Items = Product![
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8
    ];
}
impl<__Context__> Worker<__Context__, Long> for WorkLong
where
    __Context__: CanWork<State<<Long as HasItems>::Items, ()>>,
{
    fn work(__context__: &__Context__, _job: Long) {}
}
impl<__Context__> IsProviderFor<WorkerComponent, __Context__, (Long)> for WorkLong
where
    __Context__: CanWork<State<<Long as HasItems>::Items, ()>>,
{}
///Provider `WorkLong` for [`Worker`].
pub struct WorkLong;
impl<__Context__, Item, Rest, Done> Worker<__Context__, State<Cons<Item, Rest>, Done>>
for WorkStep
where
    __Context__: CanWork<State<Rest, (Item, Item, Done)>>,
{
    fn work(__context__: &__Context__, _job: State<Cons<Item, Rest>, Done>) {}
}
impl<
    __Context__,
    Item,
    Rest,
    Done,
> IsProviderFor<WorkerComponent, __Context__, (State<Cons<Item, Rest>, Done>)>
for WorkStep
where
    __Context__: CanWork<State<Rest, (Item, Item, Done)>>,
{}
///Provider `WorkStep` for [`Worker`].
pub struct WorkStep;
impl<__Context__, Done> Worker<__Context__, State<Nil, Done>> for WorkEnd {
    fn work(__context__: &__Context__, _job: State<Nil, Done>) {}
}
impl<__Context__, Done> IsProviderFor<WorkerComponent, __Context__, (State<Nil, Done>)>
for WorkEnd {}
///Provider `WorkEnd` for [`Worker`].
pub struct WorkEnd;
pub struct App;
impl DelegateComponent<WorkerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@WorkerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WorkerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@WorkerComponent),
    >: IsProviderFor<WorkerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<WorkerComponent, PathCons<Long, __Wildcard__>>> for App {
    type Delegate = WorkLong;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<WorkerComponent, PathCons<Long, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    WorkLong: IsProviderFor<
        PathCons<WorkerComponent, PathCons<Long, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    Item,
    Rest,
    Done,
    __Wildcard__,
> DelegateComponent<
    PathCons<WorkerComponent, PathCons<State<Cons<Item, Rest>, Done>, __Wildcard__>>,
> for App {
    type Delegate = WorkStep;
}
impl<
    Item,
    Rest,
    Done,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<WorkerComponent, PathCons<State<Cons<Item, Rest>, Done>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    WorkStep: IsProviderFor<
        PathCons<WorkerComponent, PathCons<State<Cons<Item, Rest>, Done>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    Done,
    __Wildcard__,
> DelegateComponent<PathCons<WorkerComponent, PathCons<State<Nil, Done>, __Wildcard__>>>
for App {
    type Delegate = WorkEnd;
}
impl<
    Done,
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<WorkerComponent, PathCons<State<Nil, Done>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    WorkEnd: IsProviderFor<
        PathCons<WorkerComponent, PathCons<State<Nil, Done>, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<WorkerComponent, Long> for App {}
fn main() {}
