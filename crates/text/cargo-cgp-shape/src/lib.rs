#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod enum_shape;
mod shape_name;
mod struct_shape;

pub use enum_shape::{render_enum_shape, render_variant};
pub use shape_name::shape_name;
pub use struct_shape::{ShapeTag, render_struct_shape};
