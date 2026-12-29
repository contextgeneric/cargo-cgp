//! Resugaring one expanded source file, end to end.

use crate::options::ExpandOptions;
use crate::resugar::resugar_file;
use crate::resugar::spacing::tighten_sugar_bodies;
use crate::select::select_items;
use crate::unknown_syntax::parse_known;

/// Resugar the CGP constructs in `source`, the compiler's printed expansion, and return it
/// re-printed: narrowed to `options`' item, and empty when that matches nothing. A block with
/// syntax that `syn` does not know keeps the compiler's text, and so does all of `source` when
/// that syntax stands in no block; see
/// `cgp-knowledge-base/cargo-cgp/implementation/expand-command.md`.
pub fn resugar_expanded_source(source: &str, options: &ExpandOptions) -> String {
    let Some(mut known) = parse_known(source) else {
        return source.to_owned();
    };

    if let Some(item) = &options.item
        && !select_items(&mut known.file, item)
    {
        return String::new();
    }

    resugar_file(&mut known.file);
    // The printer spaces a macro body's tokens apart, so the resugared calls are tightened after
    // printing; see `resugar::spacing`. What was set aside is put back after that, as it was.
    let printed = tighten_sugar_bodies(&prettyplease::unparse(&known.file));
    known.restore(&printed)
}
