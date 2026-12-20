//! The type of a local binding, read from what declares it.

use rustc_hir::def::{CtorOf, DefKind, Res};
use rustc_hir::{self as hir, Expr, ExprKind, HirId, PatKind, QPath};
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

use super::ExprTyper;
use crate::resolve::query::{declared_binding_ty, lower_hir_ty};

impl<'tcx> ExprTyper<'_, 'tcx> {
    /// The type of the binding a path resolves to, references kept. A `let` gives its annotation,
    /// or its initializer's type when it has none, and a fn parameter its declared type, as
    /// written. A field of a tuple-struct or tuple-variant pattern takes the field's type
    /// ([`pattern_field_ty`](Self::pattern_field_ty)). A `ref` or `ref mut` binding takes a
    /// reference to that type, and a `ref pin` binding is not read.
    pub(super) fn binding_ty(&self, binding: HirId) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        let value_ty = self.bound_value_ty(binding)?;
        let hir::Node::Pat(hir::Pat {
            kind: PatKind::Binding(hir::BindingMode(by_ref, _), ..),
            ..
        }) = tcx.hir_node(binding)
        else {
            return Some(value_ty);
        };
        match by_ref {
            hir::ByRef::No => Some(value_ty),
            hir::ByRef::Yes(hir::Pinnedness::Not, mutbl) => {
                Some(Ty::new_ref(tcx, tcx.lifetimes.re_erased, value_ty, *mutbl))
            }
            hir::ByRef::Yes(hir::Pinnedness::Pinned, _) => None,
        }
    }

    /// The type of the value a binding binds, before a `ref` binding's reference.
    fn bound_value_ty(&self, binding: HirId) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        match tcx.parent_hir_node(binding) {
            hir::Node::LetStmt(let_stmt) => match let_stmt.ty {
                Some(annotation) => lower_hir_ty(tcx, annotation),
                None => self.ty(let_stmt.init?),
            },
            hir::Node::Param(_) => lower_hir_ty(tcx, declared_binding_ty(tcx, binding)?),
            hir::Node::Pat(_) => self.pattern_field_ty(binding),
            _ => None,
        }
    }

    /// The type of a binding that a tuple-struct or tuple-variant pattern takes out of a value
    /// (`Err(remainder)`), in a `let`, an `if let`, or a `match` arm: the field's type, from the
    /// type of the value the pattern matches. `None` for any other pattern shape.
    fn pattern_field_ty(&self, binding: HirId) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        // Walk up from the binding to the pattern's root, recording each tuple-struct field it
        // sits in.
        let mut fields: Vec<(DefId, usize)> = Vec::new();
        let mut current = binding;
        let root_ty = loop {
            match tcx.parent_hir_node(current) {
                hir::Node::Pat(parent) => {
                    let PatKind::TupleStruct(QPath::Resolved(None, path), pats, dotdot) =
                        parent.kind
                    else {
                        return None;
                    };
                    if dotdot.as_opt_usize().is_some() {
                        return None;
                    }
                    let Res::Def(DefKind::Ctor(_, _), ctor_did) = path.res else {
                        return None;
                    };
                    let index = pats.iter().position(|pat| pat.hir_id == current)?;
                    fields.push((ctor_did, index));
                    current = parent.hir_id;
                }
                hir::Node::LetStmt(let_stmt) => {
                    break match let_stmt.ty {
                        Some(ty) => lower_hir_ty(tcx, ty)?,
                        None => self.ty(let_stmt.init?)?,
                    };
                }
                hir::Node::Expr(Expr {
                    kind: ExprKind::Let(let_expr),
                    ..
                }) => break self.ty(let_expr.init)?,
                hir::Node::Arm(_) => {
                    let hir::Node::Expr(Expr {
                        kind: ExprKind::Match(scrutinee, ..),
                        ..
                    }) = tcx.parent_hir_node(tcx.parent_hir_id(current))
                    else {
                        return None;
                    };
                    break self.ty(scrutinee)?;
                }
                _ => return None,
            }
        };
        fields
            .into_iter()
            .rev()
            .try_fold(self.resolve(root_ty), |ty, (ctor_did, index)| {
                let ty::Adt(adt, args) = ty.kind() else {
                    return None;
                };
                let variant_owner = match tcx.def_kind(ctor_did) {
                    DefKind::Ctor(CtorOf::Variant, _) => tcx.parent(tcx.parent(ctor_did)),
                    _ => tcx.parent(ctor_did),
                };
                if variant_owner != adt.did() {
                    return None;
                }
                let field = adt
                    .variant_with_ctor_id(ctor_did)
                    .fields
                    .iter()
                    .nth(index)?;
                Some(self.resolve(field.ty(tcx, args).skip_norm_wip()))
            })
    }
}
