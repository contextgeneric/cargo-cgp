#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod tree;

pub use tree::{DependencyTree, render_dependency_forest, render_dependency_tree};
