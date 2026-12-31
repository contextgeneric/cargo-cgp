//! Providers that change a field that their context does not give.
//!
//! An `#[implicit] count: &mut u32` needs `HasFieldMut`, which also has an impl for each type with
//! `DerefMut`. The cause is still the field, as for a read: `Lacking` has no field `count`,
//! `Underived` has it without the derive, and `Wrapper` dereferences to a struct without the
//! derive. `Unnamed` lacks the field behind an `Option<&mut String>`, and `Login` the one that a
//! getter on a request changes. `ReadOnly` gives the field through `Deref`, so it lacks `DerefMut`
//! alone, and the message says that.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E111 CGP-E117

use core::ops::{Deref, DerefMut};

use cgp::prelude::*;

#[cgp_component(Counter)]
pub trait CanCount {
    fn count(&mut self);
}

#[cgp_impl(new CountUp)]
impl Counter {
    fn count(&mut self, #[implicit] count: &mut u32) {
        *count += 1;
    }
}

#[cgp_impl(new ClearNickname)]
impl Counter {
    fn count(&mut self, #[implicit] nickname: Option<&mut String>) {
        if let Some(nickname) = nickname {
            nickname.clear();
        }
    }
}

#[cgp_auto_getter]
pub trait HasUserMut {
    fn user(&mut self) -> &mut String;
}

#[cgp_component(RequestCleaner)]
pub trait CanClean<Request> {
    fn clean(&self, request: &mut Request);
}

#[cgp_impl(new CleanUser)]
impl<Request: HasUserMut> RequestCleaner<Request> {
    fn clean(&self, request: &mut Request) {
        request.user().clear();
    }
}

#[derive(HasField)]
pub struct Lacking {
    pub name: String,
}

pub struct Underived {
    pub count: u32,
}

pub struct Inner {
    pub count: u32,
}

pub struct Wrapper {
    pub inner: Inner,
}

impl Deref for Wrapper {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.inner
    }
}

impl DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Inner {
        &mut self.inner
    }
}

#[derive(HasField)]
pub struct Unnamed {
    pub name: String,
}

#[derive(HasField)]
pub struct Stats {
    pub count: u32,
}

pub struct ReadOnly {
    pub stats: Stats,
}

impl Deref for ReadOnly {
    type Target = Stats;

    fn deref(&self) -> &Stats {
        &self.stats
    }
}

#[derive(HasField)]
pub struct Login {
    pub password: String,
}

pub struct App;

delegate_components! { Lacking { CounterComponent: CountUp } }
delegate_components! { Underived { CounterComponent: CountUp } }
delegate_components! { Wrapper { CounterComponent: CountUp } }
delegate_components! { Unnamed { CounterComponent: ClearNickname } }
delegate_components! { ReadOnly { CounterComponent: CountUp } }
delegate_components! { App { RequestCleanerComponent: CleanUser } }

check_components! { Lacking { CounterComponent } }
check_components! { Underived { CounterComponent } }
check_components! { Wrapper { CounterComponent } }
check_components! { Unnamed { CounterComponent } }
check_components! { ReadOnly { CounterComponent } }
check_components! { App { RequestCleanerComponent: Login } }

fn main() {}
