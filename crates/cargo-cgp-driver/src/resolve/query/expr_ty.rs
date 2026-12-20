//! Reading an expression's type from its syntax and from declared signatures, never from typeck
//! results, which the emitter cannot force.

use rustc_hir::def::{CtorKind, CtorOf, DefKind, Res};
use rustc_hir::{self as hir, Expr, ExprKind, QPath};
use rustc_infer::infer::InferCtxt;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::DUMMY_SP;

use crate::resolve::query::{
    call_output_ty, declared_binding_ty, instantiate_written, item_ty, lower_hir_ty, peel_hir_refs,
    written_args,
};

/// How a caller reads an expression's type. Each reading keeps the answers of one caller,
/// `receiver_context` or `expr_written_ty`. The two read some shapes differently and decline
/// different sets of them.
#[derive(Clone, Copy)]
pub enum Reading<'a, 'tcx> {
    /// The call-site receiver's reading, the context beneath the receiver. A binding is followed
    /// to its annotation, its initializer, or its parameter type, and a struct literal, a
    /// unit-struct value, a const, or a static takes its item's identity type. A call takes its
    /// callee's declared output. A reference or dereference expression is read through, and a
    /// binding's declared type and a call's output lose their references.
    Receiver,
    /// An argument's written type, in `infcx`: a unit-struct or unit-variant value and a struct
    /// literal take their written arguments, and a reference keeps its layer. A tuple keeps its
    /// shape, each unread element a fresh variable of `infcx`. A literal of definite type, a
    /// non-generic const, and a call's declared output are read as well.
    Written(&'a InferCtxt<'tcx>),
}

/// The expression typer that the anchors' type readers call, under the [`Reading`] its caller
/// chooses. The data-call anchor reads a data operation's output and a pattern's binding itself,
/// in `call_site/chain.rs`, and calls the typer for every other expression.
pub struct ExprTyper<'a, 'tcx> {
    /// The type context the declared signatures and item types come from.
    pub tcx: TyCtxt<'tcx>,
    /// The caller's reading.
    pub reading: Reading<'a, 'tcx>,
}

impl<'a, 'tcx> ExprTyper<'a, 'tcx> {
    /// The typer under [`Reading::Receiver`].
    pub fn receiver(tcx: TyCtxt<'tcx>) -> Self {
        Self {
            tcx,
            reading: Reading::Receiver,
        }
    }

    /// The typer under [`Reading::Written`], in `infcx`.
    pub fn written(infcx: &'a InferCtxt<'tcx>) -> Self {
        Self {
            tcx: infcx.tcx,
            reading: Reading::Written(infcx),
        }
    }

    /// The type `expr` has under the typer's reading, read from its syntax and from declared
    /// signatures, never from typeck results. `None` for a shape the reading does not read, or one
    /// whose type does not lower.
    ///
    /// Postcondition (assumed from the callers of the old readers, `receiver_context` and
    /// `expr_written_ty`): under [`Reading::Written`], a `Some(ty)` is the type that the syntax of
    /// `expr` and its items' declarations give it, with a fresh variable for each tuple element
    /// left unread. Under [`Reading::Receiver`], a `Some(ty)` is the identity type of the item that
    /// `expr` names, the declared type beneath a binding's references, or the declared output
    /// beneath a call's references. The receiver reading reaches that type through any reference
    /// or dereference in `expr`, and through the initializer of the untyped `let` that declares a
    /// path's binding.
    pub fn ty(&self, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
        let receiver = matches!(self.reading, Reading::Receiver);
        match expr.kind {
            ExprKind::Path(QPath::Resolved(None, path)) => self.path_ty(path),
            ExprKind::Struct(qpath, ..) => self.struct_ty(qpath),
            ExprKind::AddrOf(_, mutbl, inner) => match self.reading {
                Reading::Receiver => self.ty(inner),
                Reading::Written(_) => Some(Ty::new_ref(
                    self.tcx,
                    self.tcx.lifetimes.re_erased,
                    self.ty(inner)?,
                    mutbl,
                )),
            },
            ExprKind::Unary(hir::UnOp::Deref, inner) if receiver => self.ty(inner),
            ExprKind::Tup(elems) => self.tuple_ty(elems),
            ExprKind::Lit(lit) if !receiver => lit_ty(self.tcx, &lit),
            ExprKind::Call(callee, _) => {
                let output = call_output_ty(self.tcx, callee)?;
                Some(if receiver { output.peel_refs() } else { output })
            }
            _ => None,
        }
    }

    /// The type of a path to a value: a binding, a unit struct or unit variant, a const, or a
    /// static, as the reading reads each.
    fn path_ty(&self, path: &hir::Path<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx;
        let receiver = matches!(self.reading, Reading::Receiver);
        match path.res {
            Res::Local(binding) if receiver => self.binding_ty(binding),
            // A unit-struct value used directly (`MyCliApp.handle(…)`) resolves to the struct's
            // const constructor.
            Res::Def(DefKind::Ctor(CtorOf::Struct, CtorKind::Const), ctor_did) if receiver => {
                item_ty(tcx, tcx.parent(ctor_did))
            }
            // A unit-struct or unit-variant value written as an argument: its type is the ADT,
            // with whatever arguments the path writes (defaults filled in; a generic ADT with none
            // written stays unknown).
            Res::Def(DefKind::Ctor(ctor_of, CtorKind::Const), ctor_did) if !receiver => {
                let adt_did = match ctor_of {
                    CtorOf::Struct => tcx.parent(ctor_did),
                    CtorOf::Variant => tcx.parent(tcx.parent(ctor_did)),
                };
                instantiate_written(tcx, adt_did, written_args(tcx, path)?)
            }
            Res::Def(DefKind::Const | DefKind::Static { .. }, did) if receiver => item_ty(tcx, did),
            Res::Def(DefKind::Const, did) if tcx.generics_of(did).is_empty() => item_ty(tcx, did),
            _ => None,
        }
    }

    /// The type of a struct literal, by its path to a struct.
    fn struct_ty(&self, qpath: &QPath<'tcx>) -> Option<Ty<'tcx>> {
        let QPath::Resolved(None, path) = qpath else {
            return None;
        };
        let Res::Def(DefKind::Struct, did) = path.res else {
            return None;
        };
        match self.reading {
            Reading::Receiver => item_ty(self.tcx, did),
            Reading::Written(_) => {
                instantiate_written(self.tcx, did, written_args(self.tcx, path)?)
            }
        }
    }

    /// The type of a tuple literal under [`Reading::Written`], whose *shape* is written whether or
    /// not every element's type is. An element the call does not type becomes a fresh inference
    /// variable, which [`unknowns_to_placeholders`](super::unknowns_to_placeholders) later folds
    /// into a placeholder with the rest of the seed. The tuple's arity and its written elements are
    /// then recovered even beside an unknown one. Providers destructure their
    /// input on the tuple shape (`HandleIf`'s `(InputCond, InputBranch)`), so collapsing the whole
    /// tuple to one flat unknown would leave such a provider's impl unmatched and hide a cause
    /// inside a *known* branch. The leaves it cannot type stay unknown and are never reported.
    fn tuple_ty(&self, elems: &[Expr<'tcx>]) -> Option<Ty<'tcx>> {
        let Reading::Written(infcx) = self.reading else {
            return None;
        };
        let tys: Vec<Ty<'tcx>> = elems
            .iter()
            .map(|elem| self.ty(elem).unwrap_or_else(|| infcx.next_ty_var(DUMMY_SP)))
            .collect();
        Some(Ty::new_tup(self.tcx, &tys))
    }

    /// The type of the binding a receiver path resolves to, its references peeled, since a
    /// receiver's context is the ADT beneath them. A `let` with a type annotation supplies it
    /// directly; a `let` without one is typed by its initializer expression (a struct literal,
    /// usually); a fn parameter is typed by the matching input of the enclosing signature. All
    /// three are syntactic, and no typeck results are consulted.
    fn binding_ty(&self, binding: hir::HirId) -> Option<Ty<'tcx>> {
        let tcx = self.tcx;
        if let hir::Node::LetStmt(let_stmt) = tcx.parent_hir_node(binding)
            && let_stmt.ty.is_none()
        {
            return self.ty(let_stmt.init?);
        }
        declared_binding_ty(tcx, binding)
            .map(|ty| peel_hir_refs(ty))
            .and_then(|ty| lower_hir_ty(tcx, ty))
    }
}

/// The definite type of a literal: `None` for the suffixless numerics whose type only inference
/// decides.
pub fn lit_ty<'tcx>(tcx: TyCtxt<'tcx>, lit: &hir::Lit) -> Option<Ty<'tcx>> {
    use rustc_ast::{LitFloatType, LitIntType, LitKind};
    match lit.node {
        LitKind::Str(..) => Some(Ty::new_imm_ref(
            tcx,
            tcx.lifetimes.re_erased,
            tcx.types.str_,
        )),
        LitKind::Bool(_) => Some(tcx.types.bool),
        LitKind::Char(_) => Some(tcx.types.char),
        LitKind::Byte(_) => Some(tcx.types.u8),
        LitKind::Int(_, LitIntType::Signed(int)) => Some(Ty::new_int(tcx, int)),
        LitKind::Int(_, LitIntType::Unsigned(uint)) => Some(Ty::new_uint(tcx, uint)),
        LitKind::Float(_, LitFloatType::Suffixed(float)) => Some(Ty::new_float(tcx, float)),
        _ => None,
    }
}
