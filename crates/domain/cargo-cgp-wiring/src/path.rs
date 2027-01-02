//! Reading a redirect path: its spelling and its segments.

use cargo_cgp_facts::{CanSplitPath, HasTyType};
use cgp::prelude::*;

/// Spelling a path as a program writes it.
#[cgp_component(PathRenderer)]
#[prefix(@cargo_cgp.wiring in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRenderPath {
    /// The `@`-path that `path` is, such as `@app.GreeterComponent`, or `None` when `path` is no
    /// path, and when a segment of it has no spelling, as a name that starts with a capital has
    /// none.
    ///
    /// What ends a path is a path without a segment: `Nil` reads as `@`, and so does the parameter
    /// that a macro adds. A decision that needs a segment asks [`CanListPathSegments`] for them.
    ///
    /// A type in the path prints as in the compiler's own messages, by its shortest path, and with
    /// its lifetimes erased. A parameter prints by its name, except for the one that a macro adds
    /// at the end of a key, which is left out.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn render_path(&self, path: Ty) -> Option<String>;
}

/// The segments of `path` in order, without what ends the path. A type that is no path has none.
#[cgp_fn(CanListPathSegments)]
#[uses(CanSplitPath)]
#[use_type(HasTyType.Ty)]
pub fn path_segments(&self, path: Ty) -> Vec<Ty> {
    let mut segments = Vec::new();
    let mut rest = path;
    while let Some((segment, tail)) = self.split_path(rest) {
        segments.push(segment);
        rest = tail;
    }
    segments
}
