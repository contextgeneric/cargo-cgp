//! A long lookup that ends, in a program whose own code goes past the recursion limit too.
//!
//! `WorkStep` takes one item off a list of sixty at every step, and the compiler gives up on the
//! lookup, though it ends. `ask` needs `Deep` for a tuple that is nested 170 times, and rustc warns
//! that a later release will not accept that depth. That warning is about the program, so it stays,
//! though the tool leaves out one of the same name that its own questions to the solver cause.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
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
