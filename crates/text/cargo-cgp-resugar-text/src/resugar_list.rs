//! Post-processor: resugar the `Product!`/`Sum!` type-level lists and their `Struct!`/`Enum!`
//! forms, on an exact structural match only.
//!
//! Runs after [`resugar_symbol`](fn@super::resugar_symbol). See
//! `cgp-knowledge-base/cargo-cgp/implementation/resugaring.md`.

use cargo_cgp_item_names::{CONS_TYPE, EITHER_TYPE, FIELD_TYPE, INDEX_TYPE, NIL_TYPE, VOID_TYPE};
use cargo_cgp_shape::{ShapeTag, render_enum_shape, render_struct_shape};
use cargo_cgp_syntax::{NameStart, after_opening, find_opening, opening_len};

use crate::spine::scan_head_tail;

/// Which type-level list a spine is: the cell/terminator names it is built from and the surface
/// macros it resugars to (the plain list, and the record/variant form when every element is a
/// field).
#[derive(Clone, Copy)]
enum ListKind {
    /// `Cons<…, Nil>`: a `Product!`, or a `Struct!` when every element is a `Field` cell.
    Product,
    /// `Either<…, Void>`: a `Sum!`, or an `Enum!` when every element is a named `Field` cell.
    Sum,
}

impl ListKind {
    /// The spine cell type name (`Cons` / `Either`).
    fn cell(self) -> &'static str {
        match self {
            ListKind::Product => CONS_TYPE,
            ListKind::Sum => EITHER_TYPE,
        }
    }

    /// The spine terminator type name (`Nil` / `Void`).
    fn terminator(self) -> &'static str {
        match self {
            ListKind::Product => NIL_TYPE,
            ListKind::Sum => VOID_TYPE,
        }
    }

    /// The plain list macro used when the elements are not all named fields.
    fn list_macro(self) -> &'static str {
        match self {
            ListKind::Product => "Product!",
            ListKind::Sum => "Sum!",
        }
    }
}

/// Rewrite every well-formed `Cons`/`Either` spine in `text` to its surface form, returning the
/// rewritten text when any was rewritten (and `None` otherwise). A spine that does not close on its
/// exact terminator is emitted unchanged and scanning resumes past its opening token.
pub fn resugar_lists(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;

    while let Some((index, kind)) = next_cell(rest) {
        out.push_str(&rest[..index]);
        let candidate = &rest[index..];
        match parse_spine(candidate, kind) {
            Some((rendered, consumed)) => {
                out.push_str(&rendered);
                rest = &candidate[consumed..];
                changed = true;
            }
            None => {
                let (opening, after) = candidate.split_at(opening_len(kind.cell()));
                out.push_str(opening);
                rest = after;
            }
        }
    }

    out.push_str(rest);
    changed.then_some(out)
}

/// Find the next standalone `Cons<` or `Either<` in `text`: the start of a spine to try. The name
/// must stand alone, so a `Cons<` inside `PathCons<` (or any name ending in the cell's) is not
/// mistaken for a spine cell.
fn next_cell(text: &str) -> Option<(usize, ListKind)> {
    [ListKind::Product, ListKind::Sum]
        .into_iter()
        .filter_map(|kind| Some((find_opening(text, kind.cell(), NameStart::Alone)?, kind)))
        .min_by_key(|&(index, _)| index)
}

/// Parse a `Cons`/`Either` spine at the start of `input` (which begins with the cell's opening
/// token) and render it as its surface form, returning that and the bytes consumed. `None` on any
/// spine that is not the cell all the way down to its exact terminator, or whose tail cell is not
/// the whole remaining tail (a malformed or open-ended spine, which must not be silently
/// rewritten).
fn parse_spine(input: &str, kind: ListKind) -> Option<(String, usize)> {
    let cell = kind.cell();
    let (head, tail, inner_len) = scan_head_tail(after_opening(input, cell)?)?;
    let consumed = opening_len(cell) + inner_len;

    let mut elems = vec![head.trim()];
    let mut tail = tail.trim();
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > 4096 {
            return None;
        }
        if tail == kind.terminator() {
            break;
        }
        let (tail_head, tail_tail, tail_inner_len) = scan_head_tail(after_opening(tail, cell)?)?;
        // The tail's cell must be the whole tail: nothing may trail it, or the spine is malformed.
        if opening_len(cell) + tail_inner_len != tail.len() {
            return None;
        }
        elems.push(tail_head.trim());
        tail = tail_tail.trim();
    }

    Some((render(kind, &elems), consumed))
}

/// Render a spine's element list as its surface form: the `Struct!`/`Enum!` shape when every
/// element is a `Field` cell and the shape has an exact spelling, otherwise the plain list macro.
/// Each element (or field value) is resugared recursively so a nested spine resugars in turn.
fn render(kind: ListKind, elems: &[&str]) -> String {
    if let Some(fields) = field_cells(elems) {
        let shape = match kind {
            ListKind::Product => render_struct_shape(&fields),
            ListKind::Sum => render_enum_shape(
                &fields
                    .into_iter()
                    .map(|(tag, value)| (tag, (value != NIL_TYPE).then_some(value)))
                    .collect::<Vec<_>>(),
            ),
        };
        if let Some(shape) = shape {
            return shape;
        }
    }
    let body = elems
        .iter()
        .map(|elem| resugar_element(elem))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{}[{body}]", kind.list_macro())
}

/// Interpret every element as a `Field<Tag, Value>` cell, returning each tag and rendered value, or
/// `None` if any element is not such a cell, so the caller keeps the plain list form. The value is
/// resugared recursively.
fn field_cells(elems: &[&str]) -> Option<Vec<(ShapeTag, String)>> {
    elems
        .iter()
        .map(|elem| {
            let elem = elem.trim();
            let after = after_opening(elem, FIELD_TYPE)?;
            let (tag, value, inner_len) = scan_head_tail(after)?;
            // `Field<…>` must be the whole element: a trailing `::Something` or arguments mean it
            // is not a bare field cell.
            if opening_len(FIELD_TYPE) + inner_len != elem.len() {
                return None;
            }
            Some((shape_tag(tag.trim())?, resugar_element(value.trim())))
        })
        .collect()
}

/// Recursively resugar a single element's text, so a nested `Cons`/`Either` spine inside it becomes
/// its own surface form; text with no spine is returned unchanged.
fn resugar_element(elem: &str) -> String {
    resugar_lists(elem).unwrap_or_else(|| elem.to_owned())
}

/// The tag of a `Field` cell: the name inside a `Symbol!("name")` tag, or the position inside an
/// `Index<N>` tag. `None` for any other tag. Only an unescaped symbol literal is read, so a name
/// that cannot be read back verbatim leaves the list as its plain form rather than being decoded by
/// guesswork. Meant to run after [`resugar_symbol`](fn@super::resugar_symbol) has already produced
/// the `Symbol!("…")` surface form.
fn shape_tag(tag: &str) -> Option<ShapeTag> {
    if let Some(index) = after_opening(tag, INDEX_TYPE).and_then(|rest| rest.strip_suffix('>')) {
        if !index.is_empty() && index.chars().all(|c| c.is_ascii_digit()) {
            return index.parse().ok().map(ShapeTag::Index);
        }
        return None;
    }
    let inner = tag.strip_prefix("Symbol!(\"")?.strip_suffix("\")")?;
    if inner.contains('"') || inner.contains('\\') {
        return None;
    }
    Some(ShapeTag::Name(inner.to_owned()))
}
