//! The expression typer and the shapes it reads without a call.

use rustc_hir::def::{CtorKind, CtorOf, DefKind, Res};
use rustc_hir::{self as hir, Expr, ExprKind, MatchSource, QPath};
use rustc_infer::infer::InferCtxt;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _};
use rustc_span::{DUMMY_SP, sym};
use rustc_trait_selection::traits::{ObligationCause, ObligationCtxt};

use super::method::method_turbofish;
use crate::resolve::query::{instantiate_written, item_ty, lower_const_lit, written_args};

/// The expression typer that the anchors' type readers call. It reads in the inference context its
/// caller supplies, so a part of a type that it does not read becomes a fresh variable of that
/// context. The caller then resolves the variable or folds it into a placeholder. Each caller
/// keeps its own policy on top: the call-site receiver peels references and takes only an ADT
/// (`receiver_context`, in the call-site anchor), and a seed's argument takes any type, its unknown
/// parts included.
pub struct ExprTyper<'a, 'tcx> {
    /// The caller's inference context.
    pub infcx: &'a InferCtxt<'tcx>,
}

impl<'a, 'tcx> ExprTyper<'a, 'tcx> {
    /// The typer reading in `infcx`.
    pub fn new(infcx: &'a InferCtxt<'tcx>) -> Self {
        Self { infcx }
    }

    /// The type context the declared signatures and item types come from.
    pub fn tcx(&self) -> TyCtxt<'tcx> {
        self.infcx.tcx
    }

    /// The type `expr` has, read from its syntax and from declared signatures, never from typeck
    /// results. `None` for a shape the typer does not read, or one whose type does not lower.
    ///
    /// Postcondition: a `Some(ty)` is the type typeck gives `expr`, before any coercion, with a
    /// fresh variable of the typer's inference context in place of each part it does not read. A
    /// method call or a type-relative call whose applicable candidates give different outputs
    /// gives `None`.
    pub fn ty(&self, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        match expr.kind {
            ExprKind::Path(QPath::Resolved(None, path)) => self.path_ty(path),
            ExprKind::Struct(qpath, fields, _) => self.struct_ty(qpath, fields),
            ExprKind::Lit(lit) => lit_ty(tcx, &lit),
            ExprKind::AddrOf(_, mutbl, inner) => Some(Ty::new_ref(
                tcx,
                tcx.lifetimes.re_erased,
                self.ty(inner)?,
                mutbl,
            )),
            ExprKind::Unary(hir::UnOp::Deref, inner) => self.deref_ty(inner),
            ExprKind::Tup(elems) => Some(self.tuple_ty(elems)),
            ExprKind::Array(elems) => self.array_ty(elems),
            ExprKind::Repeat(elem, len) => self.repeat_ty(elem, len),
            ExprKind::Call(callee, args) => self.call_ty(callee, args),
            ExprKind::MethodCall(segment, receiver, args, _) => {
                let turbofish = method_turbofish(self.tcx(), segment);
                self.method_ty(expr.hir_id, segment.ident.name, receiver, args, &turbofish)
            }
            ExprKind::Match(scrutinee, _, MatchSource::TryDesugar(_)) => self.try_ty(scrutinee),
            ExprKind::Block(block, _) => self.ty(block.expr?),
            ExprKind::DropTemps(inner) => self.ty(inner),
            _ => None,
        }
    }

    /// `ty` with every variable the typer's context has bound replaced by its value.
    pub fn resolve(&self, ty: Ty<'tcx>) -> Ty<'tcx> {
        self.infcx.deeply_resolve_ignoring_regions(ty)
    }

    /// The type of a path to a value: a binding, a unit struct or unit variant, a const, or a
    /// static.
    fn path_ty(&self, path: &hir::Path<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        match path.res {
            Res::Local(binding) => self.binding_ty(binding),
            Res::Def(DefKind::Ctor(ctor_of, CtorKind::Const), ctor_did) => {
                let adt_did = match ctor_of {
                    CtorOf::Struct => tcx.parent(ctor_did),
                    CtorOf::Variant => tcx.parent(tcx.parent(ctor_did)),
                };
                Some(self.adt_value_ty(adt_did, path))
            }
            Res::Def(DefKind::Const | DefKind::Static { .. }, did)
                if tcx.generics_of(did).is_empty() =>
            {
                item_ty(tcx, did)
            }
            _ => None,
        }
    }

    /// The type of a value of the ADT `adt_did` that `path` names: the ADT with the arguments the
    /// path writes, and a fresh variable for each one it leaves out. A value takes no parameter's
    /// default, since typeck infers each parameter that a value's path leaves out.
    pub(super) fn adt_value_ty(
        &self,
        adt_did: rustc_span::def_id::DefId,
        path: &hir::Path<'tcx>,
    ) -> Ty<'tcx> {
        let tcx = self.tcx();
        let params = tcx
            .generics_of(adt_did)
            .own_params
            .iter()
            .filter(|param| !matches!(param.kind, ty::GenericParamDefKind::Lifetime))
            .count();
        if let Some(written) = written_args(tcx, path)
            && written.len() == params
            && let Some(ty) = instantiate_written(tcx, adt_did, written)
        {
            return ty;
        }
        let args = self.infcx.fresh_args_for_item(DUMMY_SP, adt_did);
        let ocx = ObligationCtxt::new(self.infcx);
        // A variant's arguments are written on its enum's segment or on its own.
        let segment_args = path
            .segments
            .iter()
            .rev()
            .take(2)
            .find_map(|segment| segment.args);
        self.eq_written_args(&ocx, adt_did, args, segment_args);
        Ty::new_adt(tcx, tcx.adt_def(adt_did), args)
    }

    /// The type of a struct or struct-variant literal: its ADT, with each argument that the path
    /// leaves out taken from the fields' written values.
    fn struct_ty(&self, qpath: &QPath<'tcx>, fields: &[hir::ExprField<'tcx>]) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        let QPath::Resolved(None, path) = qpath else {
            return None;
        };
        let (adt_did, variant_did) = match path.res {
            Res::Def(DefKind::Struct, did) => (did, None),
            Res::Def(DefKind::Variant, did) => (tcx.parent(did), Some(did)),
            _ => return None,
        };
        let ty = self.adt_value_ty(adt_did, path);
        let ty::Adt(adt, args) = ty.kind() else {
            return None;
        };
        if args.has_non_region_infer() {
            let variant = match variant_did {
                Some(did) => adt.variant_with_id(did),
                None => adt.non_enum_variant(),
            };
            let ocx = ObligationCtxt::new(self.infcx);
            for field in fields {
                if let Some(def) = variant
                    .fields
                    .iter()
                    .find(|def| def.name == field.ident.name)
                    && let Some(written) = self.ty(field.expr)
                {
                    let declared = def.ty(tcx, args).skip_norm_wip();
                    let _ = ocx.eq(
                        &ObligationCause::dummy(),
                        ty::ParamEnv::empty(),
                        declared,
                        written,
                    );
                }
            }
        }
        Some(self.resolve(ty))
    }

    /// The type of a dereference: the pointee of a reference or a `Box`.
    fn deref_ty(&self, inner: &Expr<'tcx>) -> Option<Ty<'tcx>> {
        let ty = self.resolve(self.ty(inner)?);
        match ty.kind() {
            ty::Ref(_, pointee, _) => Some(pointee),
            _ => ty.boxed_ty(),
        }
    }

    /// The type of a tuple literal, whose *shape* is written whether or not every element's type
    /// is. An element the typer does not read becomes a fresh variable, which
    /// [`unknowns_to_placeholders`](cargo_cgp_rustc_solver::unknowns_to_placeholders) later folds
    /// into a placeholder with the rest of a seed. Providers destructure their input on the tuple
    /// shape (`HandleIf`'s `(InputCond, InputBranch)`), so collapsing the whole tuple to one
    /// unknown would leave such a provider's impl unmatched and hide a cause inside a *known*
    /// branch.
    fn tuple_ty(&self, elems: &[Expr<'tcx>]) -> Ty<'tcx> {
        let tys: Vec<Ty<'tcx>> = elems
            .iter()
            .map(|elem| {
                self.ty(elem)
                    .unwrap_or_else(|| self.infcx.next_ty_var(DUMMY_SP))
            })
            .collect();
        Ty::new_tup(self.tcx(), &tys)
    }

    /// The type of an array literal: `[T; N]`, with `T` from the first element the typer reads.
    fn array_ty(&self, elems: &[Expr<'tcx>]) -> Option<Ty<'tcx>> {
        let elem = elems.iter().find_map(|elem| self.ty(elem))?;
        Some(Ty::new_array(self.tcx(), elem, elems.len() as u64))
    }

    /// The type of a repeat expression `[elem; len]`, its length a fresh variable when it is not a
    /// literal.
    fn repeat_ty(&self, elem: &Expr<'tcx>, len: &hir::ConstArg<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        let elem = self.ty(elem)?;
        let len = lower_const_lit(tcx, len, tcx.types.usize)
            .unwrap_or_else(|| self.infcx.next_const_var(DUMMY_SP));
        Some(Ty::new_array_with_const_len(tcx, elem, len))
    }

    /// The type of a desugared `?`: the `T` of the `Result<T, E>` or `Option<T>` it is applied to,
    /// the argument of the `Try::branch` call that the desugaring matches on.
    fn try_ty(&self, scrutinee: &Expr<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx();
        let ExprKind::Call(_, [inner]) = scrutinee.kind else {
            return None;
        };
        let ty = self.resolve(self.ty(inner)?);
        let ty::Adt(adt, args) = ty.kind() else {
            return None;
        };
        let try_type = tcx.is_diagnostic_item(sym::Result, adt.did())
            || tcx.is_diagnostic_item(sym::Option, adt.did());
        try_type.then(|| args.type_at(0))
    }
}

/// The definite type of a literal: `None` for the suffixless numerics whose type only inference
/// decides.
fn lit_ty<'tcx>(tcx: TyCtxt<'tcx>, lit: &hir::Lit) -> Option<Ty<'tcx>> {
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
