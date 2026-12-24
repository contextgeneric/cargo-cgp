//! A provider that reads a tuple field, whose type is not the one that it requires.
//!
//! `GreetFirst` requires the field `Index<0>` of its context as a `u64`, and `Pair` holds a `u32`
//! there. The tool names a mismatch only for a field that a `Symbol!` tag names. For this one it
//! says that `Pair: HasField<Index<0>>` is not satisfied, although `Pair` implements it, and it
//! drops both types, which rustc's error states.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::core::field::traits::HasField;
use cgp::core::field::types::Index;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u64;
}

#[cgp_impl(new GreetFirst)]
impl Greeter
where
    Self: HasField<Index<0>, Value = u64>,
{
    fn greet(&self) -> u64 {
        *self.get_field(PhantomData::<Index<0>>)
    }
}

#[derive(HasField)]
pub struct Pair(pub u32, pub u32);

delegate_components! {
    Pair {
        GreeterComponent: GreetFirst,
    }
}

check_components! {
    Pair {
        GreeterComponent,
    }
}

fn main() {}
