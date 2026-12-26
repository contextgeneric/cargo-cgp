//! Reading the type of a name that a parameter of a function binds, also inside a pattern.
//!
//! The answer comes from the function's signature. The shared typer reads types as the source
//! writes them, so it knows no abstract type and no pattern of a parameter.

use cargo_cgp_rustc_exprs::{local_binding, param_declared_input_binder};
use rustc_hir::{self as hir, HirId, Node, Pat, PatKind};
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::symbol::Ident;

/// How a pattern goes from a value to a part of it.
#[derive(Debug, Clone, Copy)]
enum Step {
    /// To the item at a position of a tuple or a tuple struct.
    Item {
        /// The position among the patterns that are written.
        at: usize,
        /// How many patterns are written, and where a `..` stands among them.
        written: (usize, Option<usize>),
    },
    /// To the field of a struct.
    Field(Ident),
}

/// The type of the name `binding` when a parameter of a function binds it, as the function writes
/// the type. The name can stand in a pattern of tuples, structs, and references, and can come
/// through a `let` without a type, whose value is a parameter. An `async` function binds each of
/// its parameters by such a `let`. References inside the type stay, and those around a part that a
/// pattern takes are left out. Lifetimes are erased, those that the signature binds included.
///
/// `None` for another name, such as one that a closure's parameter or a `match` binds, and for a
/// pattern of another form, such as that of an enum.
pub(crate) fn param_name_ty<'tcx>(tcx: TyCtxt<'tcx>, binding: HirId) -> Option<Ty<'tcx>> {
    let mut steps = Vec::new();
    let mut inner = binding;
    let whole = loop {
        match tcx.parent_hir_node(inner) {
            Node::Pat(outer) => {
                steps.extend(step_into(outer, inner)?);
                inner = outer.hir_id;
            }
            Node::PatField(field) => {
                steps.push(Step::Field(field.ident));
                let Node::Pat(outer) = tcx.parent_hir_node(field.hir_id) else {
                    return None;
                };
                inner = outer.hir_id;
            }
            Node::Param(param) => break param_ty(tcx, param)?,
            Node::LetStmt(statement) if statement.ty.is_none() => {
                let source = local_binding(statement.init?)?;
                break param_declared_input_binder(tcx, source)?;
            }
            _ => return None,
        }
    };
    let whole = tcx.instantiate_bound_regions_with_erased(whole);
    let part = steps
        .into_iter()
        .rev()
        .try_fold(whole, |ty, step| part_ty(tcx, ty.peel_refs(), step))?;
    Some(tcx.erase_and_anonymize_regions(part))
}

/// The step from the value of `outer` to that of the pattern `inner`, which stands in it at once.
/// The inner `None` is for one that takes the whole value, behind a reference or under a name, and
/// the outer one for a pattern of another form.
fn step_into(outer: &Pat<'_>, inner: HirId) -> Option<Option<Step>> {
    let (items, rest) = match outer.kind {
        PatKind::Tuple(items, rest) | PatKind::TupleStruct(_, items, rest) => (items, rest),
        PatKind::Ref(..) | PatKind::Binding(..) => return Some(None),
        _ => return None,
    };
    let at = items.iter().position(|item| item.hir_id == inner)?;
    let written = (items.len(), rest.as_opt_usize());
    Some(Some(Step::Item { at, written }))
}

/// The type of the part of a `ty` that `step` goes to. An enum has none, since a parameter's
/// pattern takes it apart only when it has one variant.
fn part_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, step: Step) -> Option<Ty<'tcx>> {
    match (ty.kind(), step) {
        (ty::Tuple(items), Step::Item { at, written }) => {
            items.get(position(at, written, items.len())?).copied()
        }
        (ty::Adt(adt, args), step) if adt.is_struct() => {
            let fields = &adt.non_enum_variant().fields;
            let field = match step {
                Step::Item { at, written } => {
                    let at = position(at, written, fields.len())?;
                    fields.iter().nth(at)?
                }
                Step::Field(name) => fields.iter().find(|field| field.name == name.name)?,
            };
            Some(field.ty(tcx, args).skip_norm_wip())
        }
        _ => None,
    }
}

/// The position in a value of `len` items of the pattern `at`. One after a `..` counts from the
/// end.
fn position(at: usize, (written, rest): (usize, Option<usize>), len: usize) -> Option<usize> {
    match rest {
        Some(rest) if at >= rest => (at + len).checked_sub(written),
        _ => Some(at),
    }
}

/// The type of `param` in the signature of its function. `None` for the parameter of a closure.
fn param_ty<'tcx>(
    tcx: TyCtxt<'tcx>,
    param: &hir::Param<'tcx>,
) -> Option<ty::Binder<'tcx, Ty<'tcx>>> {
    let owner = tcx.hir_enclosing_body_owner(param.hir_id);
    if !tcx.def_kind(owner).is_fn_like() || tcx.is_closure_like(owner.to_def_id()) {
        return None;
    }
    let params = tcx.hir_body_owned_by(owner).params;
    let index = params
        .iter()
        .position(|other| other.hir_id == param.hir_id)?;
    let sig = tcx.fn_sig(owner).instantiate_identity().skip_norm_wip();
    let input = *sig.skip_binder().inputs().get(index)?;
    Some(sig.rebind(input))
}
