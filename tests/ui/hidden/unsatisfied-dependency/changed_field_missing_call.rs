//! Calls that change fields which the context lacks.
//!
//! `App` lacks the fields `count` and `total`. A `#[cgp_fn]` changes each one, `add_both` uses both
//! functions, and a getter lends `count` by `&mut`. The call `read_count` reads the same missing
//! field. One message names both fields, with the way from each function to its field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_fn]
pub fn read_count(&self, #[implicit] count: &u32) -> u32 {
    *count
}

#[cgp_fn]
pub fn add_count(&mut self, #[implicit] count: &mut u32) {
    *count += 1;
}

#[cgp_fn]
pub fn add_total(&mut self, #[implicit] total: &mut u64) {
    *total += 1;
}

#[cgp_fn]
#[uses(AddCount, AddTotal)]
pub fn add_both(&mut self) {
    self.add_count();
    self.add_total();
}

#[cgp_auto_getter]
pub trait HasCountMut {
    fn count(&mut self) -> &mut u32;
}

#[cgp_fn]
#[uses(HasCountMut)]
pub fn reset_count(&mut self) {
    *self.count() = 0;
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

pub fn run(app: &mut App) {
    app.read_count();
    app.add_count();
    app.add_total();
    app.add_both();
    app.reset_count();
}

fn main() {}
