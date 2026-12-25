#![feature(prelude_import)]
//! `?` on a foreign error in the arguments of `vec!` and `format!`.
//!
//! The program writes the `?`, so its caret stands there and not at the macro's call, and the tool
//! finds it as anywhere else in the body.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_ports` operation.
pub trait ParsePorts: HasErrorType {
    ///The `parse_ports` operation.
    fn parse_ports(&self, raw: &str) -> Result<Vec<u16>, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePorts for __Context__
where
    Self: HasErrorType,
{
    fn parse_ports(&self, raw: &str) -> Result<Vec<u16>, <Self as HasErrorType>::Error> {
        Ok(
            ::alloc::boxed::box_assume_init_into_vec_unsafe(
                ::alloc::intrinsics::write_box_via_move(
                    ::alloc::boxed::Box::new_uninit(),
                    [raw.parse::<u16>()?],
                ),
            ),
        )
    }
}
///The trait for the `parse_label` operation.
pub trait ParseLabel: HasErrorType {
    ///The `parse_label` operation.
    fn parse_label(&self, raw: &str) -> Result<String, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseLabel for __Context__
where
    Self: HasErrorType,
{
    fn parse_label(&self, raw: &str) -> Result<String, <Self as HasErrorType>::Error> {
        Ok(
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0}", raw.parse::< u16 > () ?))
            }),
        )
    }
}
fn main() {}
