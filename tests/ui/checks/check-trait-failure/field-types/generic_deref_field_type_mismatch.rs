//! A generic wrapper that gives its fields by `Deref`, on which a provider reads a field and a
//! position as another type.
//!
//! `Shared<Size>` dereferences to `Size`, and `Shared<Pair>` to `Pair`, by one impl for every `T`.
//! `ReadHeight` reads `height` as an `f64`, and `ReadFirst` requires the field `Index<0>` as one.
//! Both are an `i32`. The tool follows no generic impl of `Deref`, so it names each field on the
//! wrapper, with the type that the wrapper gives.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//@quality: acceptable
//@codes: CGP-E004 CGP-E101 CGP-E102 CGP-E112

use core::ops::Deref;

use cgp::core::field::traits::HasField;
use cgp::core::field::types::Index;
use cgp::prelude::*;

#[cgp_component(LengthReader)]
pub trait CanReadLength {
    fn read_length(&self) -> f64;
}

#[cgp_impl(new ReadHeight)]
impl LengthReader {
    fn read_length(&self, #[implicit] height: f64) -> f64 {
        height
    }
}

#[cgp_impl(new ReadFirst)]
impl LengthReader
where
    Self: HasField<Index<0>, Value = f64>,
{
    fn read_length(&self) -> f64 {
        *self.get_field(core::marker::PhantomData)
    }
}

#[derive(HasField)]
pub struct Size {
    pub height: i32,
}

#[derive(HasField)]
pub struct Pair(pub i32, pub i32);

pub struct Shared<T> {
    pub inner: T,
}

impl<T> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.inner
    }
}

delegate_components! {
    Shared<Size> {
        LengthReaderComponent: ReadHeight,
    }
}

delegate_components! {
    Shared<Pair> {
        LengthReaderComponent: ReadFirst,
    }
}

check_components! {
    #[check_trait(CheckSize)]
    Shared<Size> {
        LengthReaderComponent,
    }
}

check_components! {
    #[check_trait(CheckPair)]
    Shared<Pair> {
        LengthReaderComponent,
    }
}

fn main() {}
