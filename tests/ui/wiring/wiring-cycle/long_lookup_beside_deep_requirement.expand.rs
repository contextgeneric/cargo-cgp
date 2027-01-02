#![feature(prelude_import)]
//! A long lookup that ends, in a program whose own code goes past the recursion limit too.
//!
//! `WorkStep` takes one item off a list of sixty at every step, and the compiler gives up on the
//! lookup, though it ends. `ask` needs `Deep` for a tuple that is nested 170 times, and rustc warns
//! that a later release will not accept that depth. That warning is about the program, so it stays,
//! though the tool leaves out one of the same name that its own questions to the solver cause.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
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
        <__Context__ as Worker<__Context__, Job>>::work(self, job)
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
        <<__Provider__ as DelegateComponent<
            WorkerComponent,
        >>::Delegate as Worker<__Context__, Job>>::work(__context__, job)
    }
}
///Component marker for [`CanWork`].
pub struct WorkerComponent;
impl<__Context__, Job> Worker<__Context__, Job> for UseContext
where
    __Context__: CanWork<Job>,
{
    fn work(__context__: &__Context__, job: Job) {
        <__Context__ as CanWork<Job>>::work(__context__, job)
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
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Job)>>::Output,
        >>::Delegate as Worker<__Context__, Job>>::work(__context__, job)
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
pub trait Deep {}
impl Deep for u8 {}
impl<T: Deep> Deep for (T,) {}
type Ten<T> = ((((((((((T,),),),),),),),),),);
type Hundred<T> = Ten<Ten<Ten<Ten<Ten<Ten<Ten<Ten<Ten<Ten<T>>>>>>>>>>;
type Seventy<T> = Ten<Ten<Ten<Ten<Ten<Ten<Ten<T>>>>>>>;
pub fn needs_deep<T: Deep>() {}
pub fn ask() {
    needs_deep::<Hundred<Seventy<u8>>>();
}
fn main() {}
