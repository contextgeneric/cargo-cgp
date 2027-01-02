//! A lookup over a list of seventy items whose every step asks for the rest of the list in two
//! branches.
//!
//! The lookup ends in `WorkEnd`, which reads `_volume`, a field that `App` lacks. The tool gives up
//! before that, and must not say that the lookup never resolves. rustc's own error stays, which
//! does not name the field. Its advice to raise the recursion limit is right, and the field shows
//! then. The tool has to end within seconds, since a search that repeats both branches doubles at
//! every step.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: none

use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

#[cgp_component(Worker)]
pub trait CanWork<Job> {
    fn work(&self, job: Job);
}

#[cgp_component(Tester)]
pub trait CanTest<Job> {
    fn test(&self, job: Job);
}

pub struct State<Items>(pub Items);

pub trait HasItems {
    type Items;
}

pub struct Long;

impl HasItems for Long {
    type Items = Product![
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8,
    ];
}

#[cgp_impl(new WorkLong)]
#[uses(CanWork<State<<Long as HasItems>::Items>>)]
impl Worker<Long> {
    fn work(&self, _job: Long) {}
}

#[cgp_impl(new WorkStep)]
#[uses(CanWork<State<Rest>>, CanTest<State<Rest>>)]
impl<Item, Rest> Worker<State<Cons<Item, Rest>>> {
    fn work(&self, _job: State<Cons<Item, Rest>>) {}
}

#[cgp_impl(new WorkEnd)]
impl Worker<State<Nil>> {
    fn work(&self, _job: State<Nil>, #[implicit] _volume: u8) {}
}

#[cgp_impl(new TestStep)]
#[uses(CanWork<State<Rest>>, CanTest<State<Rest>>)]
impl<Item, Rest> Tester<State<Cons<Item, Rest>>> {
    fn test(&self, _job: State<Cons<Item, Rest>>) {}
}

#[cgp_impl(new TestEnd)]
impl Tester<State<Nil>> {
    fn test(&self, _job: State<Nil>) {}
}

#[derive(HasField)]
pub struct App {
    pub other: u8,
}

delegate_components! {
    App {
        open {WorkerComponent, TesterComponent};

        @WorkerComponent.Long: WorkLong,
        @WorkerComponent.<Item, Rest> State<Cons<Item, Rest>>: WorkStep,
        @WorkerComponent.State<Nil>: WorkEnd,
        @TesterComponent.<Item, Rest> State<Cons<Item, Rest>>: TestStep,
        @TesterComponent.State<Nil>: TestEnd,
    }
}

check_components! {
    App {
        WorkerComponent: Long,
    }
}

fn main() {}
