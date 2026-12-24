//! Finding where a `use` line goes in a module, as rustc places its own import suggestion
//! (`UsePlacementFinder` in `rustc_resolve`).

use rustc_hir::ItemKind;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::LocalModId;
use rustc_span::{BytePos, Span};

use crate::detect::wiring_name::UsePlace;
use crate::resolve::query::RustcFactTypes;

/// The place of a `use` line in `module`, or `None` when the module has none that the program
/// wrote.
pub fn use_place<'tcx>(
    tcx: TyCtxt<'tcx>,
    module: LocalModId,
) -> Option<UsePlace<RustcFactTypes<'tcx>>> {
    let (item_start, before_use) = use_placement(tcx, module)?;
    let (span, indent) = line_start(tcx, item_start);
    Some(UsePlace::<RustcFactTypes<'tcx>> {
        span,
        indent,
        before_use,
    })
}

/// Where a `use` line goes in `module`, and whether it goes before another `use` line: before the
/// first `use` item the program wrote, as rustc places its own import, or at the start of the
/// module's items when it has none. A `use` item with an attribute is passed over, since the line
/// inserted before it would come between the item and its attribute, which the HIR keeps without
/// a span. A place inside a macro's expansion is no place the program can edit.
fn use_placement(tcx: TyCtxt<'_>, module: LocalModId) -> Option<(Span, bool)> {
    let module_hir = tcx.hir_get_module(module).0;
    let first_use = module_hir
        .item_ids
        .iter()
        .map(|&item_id| tcx.hir_item(item_id))
        .filter(|item| {
            matches!(item.kind, ItemKind::Use(..))
                && !item.span.from_expansion()
                && tcx.hir_attrs(item.hir_id()).is_empty()
        })
        .map(|item| item.span.shrink_to_lo())
        .min_by_key(|span| span.lo());
    match first_use {
        Some(span) => Some((span, true)),
        None => {
            let inject = module_hir.spans.inject_use_span;
            (!inject.from_expansion()).then_some((inject, false))
        }
    }
}

/// Where a line inserted before the item starting at `item_start` goes, and the indentation it
/// takes: the start of the item's line when only whitespace precedes the item there, so the item
/// keeps its own line and indentation, or the item's start itself, unindented, when other code
/// precedes it on the line.
fn line_start(tcx: TyCtxt<'_>, item_start: Span) -> (Span, String) {
    let position = tcx.sess.source_map().lookup_char_pos(item_start.lo());
    let prefix: String = position
        .file
        .get_line(position.line - 1)
        .map(|line| line.chars().take(position.col.0).collect())
        .unwrap_or_default();
    if prefix.chars().all(|c| c == ' ' || c == '\t') {
        let line_start = item_start.lo() - BytePos(prefix.len() as u32);
        (item_start.with_lo(line_start).shrink_to_lo(), prefix)
    } else {
        (item_start, String::new())
    }
}
