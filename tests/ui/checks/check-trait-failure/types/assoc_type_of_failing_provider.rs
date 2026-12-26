//! A provider that compares two associated types, one of them from a component that fails.
//!
//! `UseMade` needs `Goal` to be the type that `CanMake` gives. `MakeFromSeed` gives a `u16`, but it
//! reads a `seed` that `App` lacks, so `App` does not implement `CanMake` and its `Made` stands for
//! no type. The comparison fails for that alone, and the tool reports the missing `seed`. It says
//! nothing of `Goal`, since it cannot tell which type is wanted there.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(Maker)]
pub trait CanMake {
    type Made;

    fn make(&self) -> Self::Made;
}

pub trait HasGoal {
    type Goal;
}

#[cgp_component(Finisher)]
pub trait CanFinish {
    fn finish(&self);
}

#[cgp_impl(new MakeFromSeed)]
impl Maker {
    type Made = u16;

    fn make(&self, #[implicit] seed: u16) -> u16 {
        seed
    }
}

#[cgp_impl(new UseMade)]
#[uses(CanMake)]
impl Finisher
where
    Self: HasGoal<Goal = <Self as CanMake>::Made>,
{
    fn finish(&self) {
        self.make();
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

impl HasGoal for App {
    type Goal = u8;
}

delegate_components! {
    App {
        MakerComponent: MakeFromSeed,
        FinisherComponent: UseMade,
    }
}

check_components! {
    App {
        FinisherComponent,
    }
}

fn main() {}
