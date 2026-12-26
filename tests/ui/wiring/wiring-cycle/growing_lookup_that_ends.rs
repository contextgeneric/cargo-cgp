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

//@quality: usability
//@codes: none

use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

#[cgp_component(Worker)]
pub trait CanWork<Job> {
    fn work(&self, job: Job);
}

pub struct State<Items, Done>(pub Items, pub Done);

pub trait HasItems {
    type Items;
}

pub struct Long;

impl HasItems for Long {
    type Items = Product![
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
        u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8,
    ];
}

#[cgp_impl(new WorkLong)]
#[uses(CanWork<State<<Long as HasItems>::Items, ()>>)]
impl Worker<Long> {
    fn work(&self, _job: Long) {}
}

#[cgp_impl(new WorkStep)]
#[uses(CanWork<State<Rest, (Item, Item, Done)>>)]
impl<Item, Rest, Done> Worker<State<Cons<Item, Rest>, Done>> {
    fn work(&self, _job: State<Cons<Item, Rest>, Done>) {}
}

#[cgp_impl(new WorkEnd)]
impl<Done> Worker<State<Nil, Done>> {
    fn work(&self, _job: State<Nil, Done>) {}
}

pub struct App;

delegate_components! {
    App {
        open WorkerComponent;

        @WorkerComponent.Long: WorkLong,
        @WorkerComponent.<Item, Rest, Done> State<Cons<Item, Rest>, Done>: WorkStep,
        @WorkerComponent.<Done> State<Nil, Done>: WorkEnd,
    }
}

check_components! {
    App {
        WorkerComponent: Long,
    }
}

fn main() {}
