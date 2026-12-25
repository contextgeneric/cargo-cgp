//! Rendering a type to its dependency-tree form, resugaring CGP's type-level spines.

use cargo_cgp_facts::{HasTyType, TyRenderer, TyRendererComponent};
use cargo_cgp_item_names::{
    CGP_BASE_TYPES_CRATE, CGP_FIELD_CRATE, CONS_TYPE, EITHER_TYPE, FIELD_TYPE, NIL_TYPE, VOID_TYPE,
};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_spine::{decode_index, decode_symbol, is_nil};
use cargo_cgp_shape::{ShapeTag, render_enum_shape, render_struct_shape};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};

use crate::resolve::label::fold_empty_lists;

/// Render a type to its dependency-tree form, resugaring CGP's list and sum spines, anchored by
/// `DefId`, to `Product!`, `Sum!`, `Struct!`, or `Enum!`, with a standalone empty list written by
/// [`fold_empty_lists`].
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/resugaring.md`.
pub fn render_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> String {
    // The call-site anchor's stand-in for a parameter the call leaves to inference: render it as
    // the `_` the programmer would write, never rustc's internal placeholder form.
    if let ty::Placeholder(_) = ty.kind() {
        return "_".to_owned();
    }
    // A tuple can carry such placeholders in its elements (the call-site anchor recovers a written
    // tuple's *shape* while leaving an unwritten element a placeholder), so render it recursively
    // rather than through `to_string`, which would print the raw `!N` placeholder form. This is the
    // one non-spine structural type the anchor puts placeholders inside (a reference or ADT
    // argument stays all-or-nothing, so it never contains one).
    if let ty::Tuple(elems) = ty.kind() {
        let parts: Vec<String> = elems.iter().map(|elem| render_ty(tcx, elem)).collect();
        return match parts.as_slice() {
            [] => "()".to_owned(),
            [one] => format!("({one},)"),
            _ => format!("({})", parts.join(", ")),
        };
    }
    if let Some(elems) = cgp_spine(
        tcx,
        ty,
        CONS_TYPE,
        CGP_BASE_TYPES_CRATE,
        NIL_TYPE,
        CGP_BASE_TYPES_CRATE,
    ) {
        if let Some(shape) = field_cells(tcx, &elems).and_then(|fields| {
            let fields = fields
                .into_iter()
                .map(|(tag, value)| (tag, render_ty(tcx, value)))
                .collect::<Vec<_>>();
            render_struct_shape(&fields)
        }) {
            return shape;
        }
        return format!("Product![{}]", render_ty_list(tcx, &elems));
    }
    if let Some(elems) = cgp_spine(
        tcx,
        ty,
        EITHER_TYPE,
        CGP_FIELD_CRATE,
        VOID_TYPE,
        CGP_FIELD_CRATE,
    ) {
        if let Some(shape) = field_cells(tcx, &elems).and_then(|fields| {
            // A `Nil` payload is a unit variant, recognized by `DefId` before it is rendered.
            let variants = fields
                .into_iter()
                .map(|(tag, payload)| {
                    let rendered = (!is_nil(tcx, payload)).then(|| render_ty(tcx, payload));
                    (tag, rendered)
                })
                .collect::<Vec<_>>();
            render_enum_shape(&variants)
        }) {
            return shape;
        }
        return format!("Sum![{}]", render_ty_list(tcx, &elems));
    }
    fold_empty_lists(tcx, ty).to_string()
}

/// Interpret every element of a resugared list as a `Field<Tag, Value>` cell, returning each tag
/// and value type, or `None` if *any* element is not such a cell, so the caller keeps the plain
/// `Product!`/`Sum!` form. The `Field` cell is anchored by `DefId` to `cgp-field`, and its tag is
/// decoded from a `Symbol!` name or an `Index<N>` position.
fn field_cells<'tcx>(tcx: TyCtxt<'tcx>, elems: &[Ty<'tcx>]) -> Option<Vec<(ShapeTag, Ty<'tcx>)>> {
    elems
        .iter()
        .map(|elem| {
            let ty::Adt(def, args) = elem.kind() else {
                return None;
            };
            if !is_cgp_item(tcx, def.did(), FIELD_TYPE, CGP_FIELD_CRATE) {
                return None;
            }
            // `Field<Tag, Value>`: the tag is a `Symbol!` name or an `Index<N>` position.
            let tag = args.type_at(0);
            let tag = match decode_symbol(tcx, tag) {
                Some(name) => ShapeTag::Name(name),
                None => ShapeTag::Index(decode_index(tcx, tag)?),
            };
            Some((tag, args.type_at(1)))
        })
        .collect()
}

/// Render a spine's collected element types as a comma-separated list, each recursively through
/// [`render_ty`] so a nested spine resugars in turn.
fn render_ty_list<'tcx>(tcx: TyCtxt<'tcx>, elems: &[Ty<'tcx>]) -> String {
    elems
        .iter()
        .map(|elem| render_ty(tcx, *elem))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The head types of a CGP type-level spine `Cell<Head, Tail>` ended by `Terminator` (the element
/// list a `Product!`/`Sum!` macro was written with), or `None` when `ty` is not such a spine. The
/// first cell must be a `Cell` (a bare terminator is not resugared, so an empty list is left as its
/// terminator type), each `Cell` and the final `Terminator` are checked by `DefId` against the
/// given CGP crate, and an open-ended spine (a tail that is neither another `Cell` nor the
/// terminator, such as a generic "rest" parameter) declines so only a fully-terminated list is
/// resugared.
fn cgp_spine<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    cell: &str,
    cell_crate: &str,
    terminator: &str,
    terminator_crate: &str,
) -> Option<Vec<Ty<'tcx>>> {
    // Require the first node to be a spine cell, so a bare terminator (an empty list) is not
    // resugared into `Product![]`/`Sum![]` where it more likely reads as its plain type.
    let ty::Adt(def, _) = ty.kind() else {
        return None;
    };
    if !is_cgp_item(tcx, def.did(), cell, cell_crate) {
        return None;
    }

    let mut elems = Vec::new();
    let mut current = ty;
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > 4096 {
            return None;
        }
        let ty::Adt(def, args) = current.kind() else {
            return None;
        };
        let did = def.did();
        if is_cgp_item(tcx, did, cell, cell_crate) {
            // `Cell<Head, Tail>`: collect the head and continue down the tail.
            elems.push(args.type_at(0));
            current = args.type_at(1);
        } else if is_cgp_item(tcx, did, terminator, terminator_crate) {
            return Some(elems);
        } else {
            // A tail that is neither a further cell nor the terminator: not a closed CGP list.
            return None;
        }
    }
}

/// Writes the compiler's type, as [`render_ty`] does.
#[cgp_impl(new RenderTyWithMacros)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TyRenderer {
    fn render_ty(&self, ty: Ty) -> String {
        render_ty(self.tcx(), ty)
    }
}
